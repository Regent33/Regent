//! What was used on which day, by chat, model and kind of work, so a person can
//! see this chat, today and the last week. The totals in `sessions` say
//! nothing about days, about what came from the provider's cache, or the price.

use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use rusqlite::{Row, Transaction, params};
use std::sync::atomic::Ordering::Relaxed;

/// One answer of a model, as its provider counted it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Used<'a> {
    pub model: &'a str,
    /// The session's source (`deacon`, `code`, `review`...) or what Regent did
    /// by itself (`title`, `library`...).
    pub kind: &'a str,
    pub input: i64,
    /// The part of `input` that came from the provider's cache.
    pub cached: i64,
    pub output: i64,
    /// In billionths of a dollar; `None` when the provider doesn't say.
    pub cost_nanos: Option<i64>,
}

impl Used<'_> {
    /// A real request has input: without any, the provider left it out.
    pub(super) fn unreported(&self) -> i64 {
        i64::from(self.input <= 0)
    }
}

/// Which answers to add up.
#[derive(Debug, Clone, Copy)]
pub enum UsageOf<'a> {
    /// A chat with what it was before it was shortened, and its agents.
    Chat(&'a str),
    /// The last days, today included.
    Days(u32),
}

/// What a line of the sum stands for.
#[derive(Debug, Clone, Copy)]
pub enum UsageBy {
    Model,
    Kind,
    Day,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UsageSum {
    pub name: String,
    pub calls: i64,
    pub input: i64,
    pub cached: i64,
    pub output: i64,
    /// The calls whose price is known: `cost_nanos` is theirs alone.
    pub priced: i64,
    pub cost_nanos: i64,
}

/// Name, sessions, tokens read, tokens written.
pub type Ever = (String, i64, i64, i64);

/// The sessions of the chat that `?1` belongs to.
const WHOLE_CHAT: &str = "WITH RECURSIVE above(id) AS (
        SELECT ?1 UNION
        SELECT s.parent_session_id FROM sessions s JOIN above ON s.id = above.id
        WHERE s.parent_session_id IS NOT NULL
    ), whole(id) AS (
        SELECT id FROM above UNION
        SELECT s.id FROM sessions s JOIN whole ON s.parent_session_id = whole.id
    ) SELECT id FROM whole";

pub(super) fn count_today(
    tx: &Transaction<'_>,
    session: &str,
    used: &Used<'_>,
) -> rusqlite::Result<()> {
    tx.prepare_cached(
        "INSERT INTO usage_days
         VALUES (date('now', 'localtime'), ?1, ?2, ?3, 1, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT DO UPDATE SET calls = calls + 1, input = input + ?4,
            cached = cached + ?5, output = output + ?6, priced = priced + ?7,
            cost_nanos = cost_nanos + ?8",
    )?
    .execute(params![
        session,
        used.model,
        used.kind,
        used.input,
        used.cached.min(used.input),
        used.output,
        i64::from(used.cost_nanos.is_some()),
        used.cost_nanos.unwrap_or(0),
    ])?;
    Ok(())
}

impl Store {
    /// Added up, the most used first; days come newest first.
    pub fn usage(&self, of: UsageOf<'_>, by: UsageBy) -> Result<Vec<UsageSum>, StoreError> {
        let (which, value) = match of {
            UsageOf::Chat(id) => (format!("session IN ({WHOLE_CHAT})"), id.to_owned()),
            UsageOf::Days(days) => (
                "day > date('now', 'localtime', ?1)".to_owned(),
                format!("-{days} days"),
            ),
        };
        let (name, order) = match by {
            UsageBy::Model => ("model", "SUM(input + output) DESC"),
            UsageBy::Kind => ("kind", "SUM(input + output) DESC"),
            UsageBy::Day => ("day", "day DESC"),
        };
        self.with_read(|conn| {
            let mut found = conn.prepare(&format!(
                "SELECT {name}, SUM(calls), SUM(input), SUM(cached), SUM(output),
                        SUM(priced), SUM(cost_nanos)
                 FROM usage_days WHERE {which} GROUP BY {name} ORDER BY {order}"
            ))?;
            let rows = found.query_map([value], |r| {
                Ok(UsageSum {
                    name: r.get(0)?,
                    calls: r.get(1)?,
                    input: r.get(2)?,
                    cached: r.get(3)?,
                    output: r.get(4)?,
                    priced: r.get(5)?,
                    cost_nanos: r.get(6)?,
                })
            })?;
            rows.collect()
        })
    }

    /// What all of a day may cost in dollars; `None`: as much as it takes. Kept
    /// here because every call is counted here: those of the agents and of jobs
    /// too, and what another window of Regent asked.
    pub fn limit_the_day(&self, dollars: Option<f64>) {
        let nanos = dollars.map_or(i64::MAX, |dollars| (dollars * 1e9) as i64);
        self.day_limit.store(nanos, Relaxed);
    }

    /// What today has cost and may cost, in dollars, once it is used up. Only
    /// calls whose provider tells the price count.
    pub fn day_used_up(&self) -> Result<Option<(f64, f64)>, StoreError> {
        let limit = self.day_limit.load(Relaxed);
        if limit == i64::MAX {
            return Ok(None);
        }
        let spent: i64 = self.with_read(|conn| {
            conn.query_row(
                "SELECT COALESCE(SUM(cost_nanos), 0) FROM usage_days
                 WHERE day = date('now', 'localtime')",
                [],
                |r| r.get(0),
            )
        })?;
        // With a limit of 0 what is free still goes.
        let used_up = spent > 0 && spent >= limit;
        Ok(used_up.then_some((spent as f64 / 1e9, limit as f64 / 1e9)))
    }

    /// Read and written in a chat since it began. More than `usage` knows of
    /// when it began before days were counted.
    pub fn chat_tokens(&self, chat: &str) -> Result<(i64, i64), StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                &format!(
                    "SELECT COALESCE(SUM(input_tokens), 0), COALESCE(SUM(output_tokens), 0)
                     FROM sessions WHERE id IN ({WHOLE_CHAT})"
                ),
                [chat],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
    }

    /// Everything since the first chat, by the kind of work (`source`) or by
    /// `model`.
    pub fn usage_ever(&self, by_model: bool) -> Result<Vec<Ever>, StoreError> {
        let name = if by_model { "model" } else { "source" };
        self.ever(&format!(
            "SELECT COALESCE({name}, ''), COUNT(*), SUM(input_tokens), SUM(output_tokens)
             FROM sessions WHERE api_call_count > 0
             GROUP BY 1 ORDER BY SUM(input_tokens + output_tokens) DESC LIMIT ?1"
        ))
    }

    /// The sessions with a title that used the most, in the same form.
    pub fn biggest_chats(&self) -> Result<Vec<Ever>, StoreError> {
        self.ever(
            "SELECT title, 1, input_tokens, output_tokens FROM sessions
             WHERE title IS NOT NULL AND api_call_count > 0
             ORDER BY input_tokens + output_tokens DESC LIMIT ?1",
        )
    }

    fn ever(&self, query: &str) -> Result<Vec<Ever>, StoreError> {
        const MOST: u32 = 8;
        self.with_read(|conn| {
            let mut found = conn.prepare(query)?;
            let row = |r: &Row<'_>| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?));
            found.query_map([MOST], row)?.collect()
        })
    }
}

#[cfg(test)]
#[path = "tests/usage_days.rs"]
mod tests;
