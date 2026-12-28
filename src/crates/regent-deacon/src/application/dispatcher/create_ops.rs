//! `create.*`: the Desktop Create page's view of the project store.
//!
//! - `create.list {}` and `create.get {slug}` read it.
//! - `create.restore {slug, version}` brings an earlier version back.
//! - `create.export {slug, format, codec?}` starts an export and answers at
//!   once with `{job}`. The work runs detached (a long RPC handler would block
//!   the turn loop), and tells the page how it went with two notifications,
//!   each tagged with the project and the job so two exports never mix:
//!   `create.export.progress {slug, job, fraction}` and
//!   `create.export.done {slug, job, paths | error}`.

use super::Dispatcher;
use crate::domain::contracts::OutboundTx;
use crate::domain::entities::{RpcNotification, RpcRequest, err_response, ok_response};
use regent_media::MediaError;
use regent_media::application::export_project::{ProjectExport, export};
use regent_media::application::project::{self, get, list, open, restore};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static JOBS: AtomicU64 = AtomicU64::new(1);

/// The owner's project store, `artifacts/create`. The page lists the owner's
/// projects only; a chat platform's live in `artifacts/chat/create`.
fn store() -> std::path::PathBuf {
    super::artifacts_ops::artifacts_root().join(super::artifacts_create::CREATE_DIR)
}

fn text<'a>(req: &'a RpcRequest, key: &str) -> Option<&'a str> {
    req.params.get(key).and_then(Value::as_str)
}

fn say(out: &OutboundTx, method: &str, params: Value) {
    if let Ok(line) = serde_json::to_string(&RpcNotification::new(method, params)) {
        out.send(line).ok();
    }
}

/// Runs one export and reports it on `out`. Every event carries `slug` and `job`.
pub(super) async fn run_export(
    store: &Path,
    slug: &str,
    job: &str,
    what: Result<ProjectExport, MediaError>,
    out: OutboundTx,
) {
    let tag = |extra: Value| {
        let mut base = json!({"slug": slug, "job": job});
        base.as_object_mut()
            .expect("an object")
            .extend(extra.as_object().cloned().unwrap_or_default());
        base
    };
    let progress = |fraction: f32| {
        say(
            &out,
            "create.export.progress",
            tag(json!({"fraction": fraction})),
        );
    };
    let done = match what.and_then(|what| {
        let held = project::hold_export(store, slug)?;
        open(store, slug).map(|p| (p, what, held))
    }) {
        Ok((project, what, _held)) => export(&project, what, progress).await,
        Err(e) => Err(e),
    };
    let body = match done {
        Ok(paths) => {
            json!({"paths": paths.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>()})
        }
        Err(e) => json!({"error": e.to_string()}),
    };
    say(&out, "create.export.done", tag(body));
}

impl Dispatcher {
    pub(super) fn create_list(&self, req: RpcRequest) {
        let rows = if req.params.get("include_archived") == Some(&Value::Bool(true)) {
            project::list_all(&store())
        } else {
            list(&store())
        };
        self.send(ok_response(req.id, json!(rows)));
    }

    pub(super) fn create_manage(&self, req: RpcRequest) {
        let Some(slug) = text(&req, "slug") else {
            return self.send(err_response(req.id, -32602, "missing slug"));
        };
        let root = store();
        let result = match req.method.as_str() {
            "create.archive" => match req.params.get("archived").and_then(Value::as_bool) {
                Some(value) => project::set_archived(&root, slug, value),
                None => return self.send(err_response(req.id, -32602, "missing archive state")),
            },
            "create.delete" if text(&req, "confirm_slug") == Some(slug) => {
                open(&root, slug).and_then(|_| project::delete(&root, slug))
            }
            _ => return self.send(err_response(req.id, -32602, "confirm the project slug")),
        };
        match result {
            Ok(()) => self.send(ok_response(req.id, json!({"ok": true}))),
            Err(e) => self.send(err_response(req.id, -32602, e.to_string())),
        }
    }

    pub(super) fn create_get(&self, req: RpcRequest) {
        let Some(slug) = text(&req, "slug") else {
            return self.send(err_response(req.id, -32602, "missing slug"));
        };
        match get(&store(), slug) {
            Ok(detail) => self.send(ok_response(req.id, json!(detail))),
            Err(e) => self.send(err_response(req.id, -32602, e.to_string())),
        }
    }

    pub(super) fn create_restore(&self, req: RpcRequest) {
        let version = req.params.get("version").and_then(Value::as_u64);
        let (Some(slug), Some(version)) = (text(&req, "slug"), version) else {
            return self.send(err_response(req.id, -32602, "missing slug or version"));
        };
        let result = u32::try_from(version)
            .map_err(|_| MediaError::Invalid("version is too large".into()))
            .and_then(|v| restore(&store(), slug, v))
            .and_then(|_| get(&store(), slug));
        match result {
            Ok(detail) => self.send(ok_response(req.id, json!(detail))),
            Err(e) => self.send(err_response(req.id, -32602, e.to_string())),
        }
    }

    pub(super) fn create_export(&self, req: RpcRequest) {
        let (Some(slug), Some(format)) = (text(&req, "slug"), text(&req, "format")) else {
            return self.send(err_response(req.id, -32602, "missing slug or format"));
        };
        let what = ProjectExport::parse(format, text(&req, "codec"), None);
        if let Err(e) = &what {
            return self.send(err_response(req.id, -32602, e.to_string()));
        }
        let job = format!("job-{}", JOBS.fetch_add(1, Ordering::Relaxed));
        let (slug, out) = (slug.to_owned(), self.out_tx.clone());
        self.send(ok_response(req.id, json!({"slug": slug, "job": job})));
        tokio::spawn(async move { run_export(&store(), &slug, &job, what, out).await });
    }
}

#[cfg(test)]
#[path = "create_ops_tests.rs"]
mod tests;
