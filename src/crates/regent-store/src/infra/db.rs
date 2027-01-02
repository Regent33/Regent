use crate::domain::errors::StoreError;
use crate::infra::schema::{
    MIGRATE_V9_BACKGROUND_SOURCE, MIGRATE_V11_USAGE_GAPS, RECONCILE_COLUMNS, SCHEMA_SQL,
    SCHEMA_VERSION,
};
use rand::RngExt;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::AtomicI64;
use std::time::Duration;

// Write-contention policy: short busy timeout, jittered
// application-level retries (avoids SQLite's deterministic-backoff convoy),
// BEGIN IMMEDIATE so lock contention surfaces at transaction start.
const BUSY_TIMEOUT_MS: u64 = 1_000;
const WRITE_MAX_RETRIES: u32 = 15;
const WRITE_RETRY_MIN_MS: u64 = 20;
const WRITE_RETRY_MAX_MS: u64 = 150;

pub struct Store {
    pub(crate) conn: Mutex<Connection>,
    // WAL lets a reader run while a write transaction is open, so reads get
    // their own read-only connection instead of queueing on the write mutex.
    // ponytail: one read conn, not a pool — add a pool if reads contend with each other
    read_conn: Option<Mutex<Connection>>,
    /// What a day may cost (`limit_the_day`), in billionths of a dollar.
    pub(crate) day_limit: AtomicI64,
}

impl Store {
    /// Opens (or creates) the database, applies pragmas, and initializes
    /// the schema. The parent directory must exist.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        let mut store = Self::init(conn)?;
        let read = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY
                | OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        read.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
        store.read_conn = Some(Mutex::new(read));
        // Migrate any legacy plaintext persona files (soul.md/about-you.md next
        // to the db) into the DB, then delete them — persona is DB-only now.
        if let Some(home) = path.parent().and_then(Path::to_str) {
            store.import_persona_files(home);
        }
        Ok(store)
    }

    /// In-memory store for tests.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        conn.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
        let store = Self {
            conn: Mutex::new(conn),
            read_conn: None,
            day_limit: AtomicI64::new(i64::MAX),
        };
        // SQLite doesn't wait by itself where another program does the same.
        store.patiently(|conn| {
            conn.pragma_update(None, "journal_mode", "WAL")?;
            conn.pragma_update(None, "synchronous", "NORMAL")?;
            conn.pragma_update(None, "foreign_keys", "ON")
        })?;
        // In one step: the App, the terminal and the gateway start together,
        // and two that added the same column ended one of them (2026-12-28).
        store.with_write(|tx| set_up(tx))?;
        store.seed_persona()?; // soul/about rows always exist (DB-backed persona)
        Ok(store)
    }

    /// Runs `f` inside a `BEGIN IMMEDIATE` transaction, retrying on
    /// busy/locked with random jitter.
    pub(crate) fn with_write<T>(
        &self,
        f: impl Fn(&rusqlite::Transaction<'_>) -> Result<T, rusqlite::Error>,
    ) -> Result<T, StoreError> {
        self.patiently(|conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let value = f(&tx)?;
            tx.commit()?;
            Ok(value)
        })
    }

    fn patiently<T>(
        &self,
        f: impl Fn(&mut Connection) -> Result<T, rusqlite::Error>,
    ) -> Result<T, StoreError> {
        for attempt in 1..=WRITE_MAX_RETRIES {
            let mut guard = self.conn.lock().expect("store mutex poisoned");
            let result = f(&mut guard);
            drop(guard);
            match result {
                Ok(value) => return Ok(value),
                Err(error) if is_busy(&error) && attempt < WRITE_MAX_RETRIES => {
                    let jitter_ms =
                        rand::rng().random_range(WRITE_RETRY_MIN_MS..=WRITE_RETRY_MAX_MS);
                    std::thread::sleep(Duration::from_millis(jitter_ms));
                }
                Err(error) if is_busy(&error) => {
                    return Err(StoreError::Contention { attempts: attempt });
                }
                Err(error) => return Err(error.into()),
            }
        }
        Err(StoreError::Contention {
            attempts: WRITE_MAX_RETRIES,
        })
    }

    pub(crate) fn with_read<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, rusqlite::Error>,
    ) -> Result<T, StoreError> {
        // In-memory stores (tests) have no separate read connection — a second
        // `:memory:` open would be a different database entirely.
        let mutex = self.read_conn.as_ref().unwrap_or(&self.conn);
        let guard = mutex.lock().expect("store mutex poisoned");
        Ok(f(&guard)?)
    }
}

/// Creates what is missing and brings an older database up to this build.
fn set_up(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(SCHEMA_SQL)?;
    conn.execute_batch(crate::infra::schema_jobs::JOBS_SCHEMA_SQL)?;
    conn.execute_batch(crate::infra::schema_board::BOARD_SCHEMA_SQL)?;
    conn.execute_batch(crate::infra::schema_gatekeeper::GATEKEEPER_SCHEMA_SQL)?;
    conn.execute_batch(crate::infra::schema_imports::IMPORTS_SCHEMA_SQL)?;
    reconcile_columns(conn)?;
    let version: Option<i64> = conn
        .query_row("SELECT version FROM schema_version LIMIT 1", [], |r| {
            r.get(0)
        })
        .optional()?;
    match version {
        None => {
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                [SCHEMA_VERSION],
            )?;
        }
        Some(v) if v == SCHEMA_VERSION => {}
        Some(v) if v < SCHEMA_VERSION => {
            // Most steps are purely additive (reconcile + IF NOT EXISTS above)
            // and need nothing here. Data migrations that DO need a statement
            // run below, each idempotent.
            if v < 9 {
                conn.execute(MIGRATE_V9_BACKGROUND_SOURCE, [])?;
            }
            if v < 11 {
                conn.execute(MIGRATE_V11_USAGE_GAPS, [])?;
            }
            conn.execute("UPDATE schema_version SET version = ?1", [SCHEMA_VERSION])?;
        }
        Some(v) => {
            tracing::warn!(
                found = v,
                expected = SCHEMA_VERSION,
                "database is newer than this build"
            );
        }
    }
    Ok(())
}

/// Adds any column listed in `RECONCILE_COLUMNS` that the live table lacks.
/// Idempotent — runs on every open.
fn reconcile_columns(conn: &Connection) -> Result<(), rusqlite::Error> {
    let jobs = crate::infra::schema_jobs::JOBS_RECONCILE_COLUMNS;
    let board = crate::infra::schema_board::BOARD_RECONCILE_COLUMNS;
    for (table, column, declaration) in RECONCILE_COLUMNS.iter().chain(jobs).chain(board) {
        let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let existing: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<_, _>>()?;
        if !existing.iter().any(|name| name == column) {
            conn.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN {column} {declaration}"
            ))?;
            // A new store gets some twenty of these: nothing to read in the logs.
            tracing::debug!(table, column, "reconciled missing column");
        }
    }
    Ok(())
}

fn is_busy(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(e, _)
            if e.code == rusqlite::ErrorCode::DatabaseBusy
                || e.code == rusqlite::ErrorCode::DatabaseLocked
    )
}

/// Unix epoch seconds as float (the timestamp convention of the store).
pub fn now_epoch() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[cfg(test)]
#[path = "db_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/open_together.rs"]
mod open_together;
