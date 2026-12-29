//! `gatekeeper.ledger`, `.why`, `.label` and `.report`: reading Phase 2's
//! evidence back (plan §12.3, §15.1 step 2.5). Never the words that were
//! sent: field names, answers, actions, labels and timing. Store reads run
//! off the dispatcher's thread, because a busy `state.db` can hold a read.

use super::Dispatcher;
use crate::application::gatekeeper_report::report;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_store::{GatekeeperDecisionRow, Store};
use serde_json::{Value, json};

const MAX_ROWS: u64 = 200;
const REPORT_ROWS: u32 = 10_000;

/// One decision as every surface shows it, its JSON columns parsed.
fn row_json(r: &GatekeeperDecisionRow) -> Value {
    let parse = |s: Option<&str>| s.and_then(|t| serde_json::from_str::<Value>(t).ok());
    json!({
        "id": r.id, "ts": r.ts, "session_id": r.session_id, "kind": r.kind, "mode": r.mode,
        "backend": r.backend, "model_answered": r.model_answered,
        "version": r.question_set_version, "fields": parse(Some(&r.state_fields)),
        "answers": parse(r.answers_json.as_deref()), "action": r.action,
        "thresholds": parse(r.threshold_json.as_deref()), "fallback": r.fallback_reason,
        "latency_ms": r.latency_ms, "cost_usd": r.cost_usd,
        "label": parse(r.label.as_deref()), "label_source": r.label_source,
    })
}

fn text(req: &RpcRequest, key: &str) -> Option<String> {
    req.params
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
}

type Read = Box<dyn FnOnce(&Store) -> Result<Value, String> + Send>;

impl Dispatcher {
    /// Runs `read` against the ledger's store, detached, and answers with it.
    fn ledger_reply(&self, req: RpcRequest, read: Read) {
        let Some(runtime) = self.gatekeeper.clone() else {
            return self.send(err_response(
                req.id,
                -32000,
                "the Gatekeeper layer is not wired",
            ));
        };
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let store = runtime.store();
            let done = tokio::task::spawn_blocking(move || read(&store)).await;
            let resp = match done.map_err(|e| e.to_string()).and_then(|r| r) {
                Ok(value) => ok_response(req.id, value),
                Err(error) => err_response(req.id, -32000, error),
            };
            if let Ok(line) = serde_json::to_string(&resp) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn gatekeeper_ledger(&self, req: RpcRequest) {
        let limit = req.params.get("limit").and_then(Value::as_u64);
        let limit = u32::try_from(limit.unwrap_or(20).clamp(1, MAX_ROWS)).unwrap_or(20);
        let (kind, sid) = (text(&req, "kind"), text(&req, "session_id"));
        self.ledger_reply(
            req,
            Box::new(move |store| {
                let rows = store
                    .gatekeeper_decisions_where(kind.as_deref(), sid.as_deref(), 0.0, limit)
                    .map_err(|e| e.to_string())?;
                Ok(json!({"decisions": rows.iter().map(row_json).collect::<Vec<_>>()}))
            }),
        );
    }

    /// The newest decision, for a session when one is named: `/why`.
    pub(super) fn gatekeeper_why(&self, req: RpcRequest) {
        let sid = text(&req, "session_id");
        self.ledger_reply(
            req,
            Box::new(move |store| {
                let rows = store
                    .gatekeeper_decisions_where(None, sid.as_deref(), 0.0, 1)
                    .map_err(|e| e.to_string())?;
                Ok(json!({"decision": rows.first().map(row_json)}))
            }),
        );
    }

    /// The owner's own verdict on a decision: the eval set's hand labels.
    pub(super) fn gatekeeper_label(&self, req: RpcRequest) {
        let id = req.params.get("id").and_then(Value::as_i64);
        let verdict = text(&req, "verdict").filter(|v| v == "correct" || v == "wrong");
        let (Some(id), Some(verdict)) = (id, verdict) else {
            let usage = "expected {id, verdict: correct | wrong}";
            return self.send(err_response(req.id, -32602, usage));
        };
        let label = json!({"verdict": verdict}).to_string();
        self.ledger_reply(
            req,
            Box::new(move |store| {
                let labelled = store
                    .label_gatekeeper_decision(id, &label, "user")
                    .map_err(|e| e.to_string())?;
                Ok(json!({"labelled": labelled}))
            }),
        );
    }

    /// Plan §5.1's evidence for one decision over the last `days` (default 7).
    pub(super) fn gatekeeper_report(&self, req: RpcRequest) {
        let kind = text(&req, "kind").unwrap_or_else(|| "turn_setup".to_owned());
        let days = req
            .params
            .get("days")
            .and_then(Value::as_u64)
            .unwrap_or(7)
            .clamp(1, 30);
        let since = regent_store::now_epoch() - days as f64 * 86_400.0;
        self.ledger_reply(
            req,
            Box::new(move |store| {
                let rows = store
                    .gatekeeper_decisions_where(Some(&kind), None, since, REPORT_ROWS)
                    .map_err(|e| e.to_string())?;
                let mut out = report(&rows);
                out["kind"] = json!(kind);
                out["days"] = json!(days);
                Ok(out)
            }),
        );
    }
}
