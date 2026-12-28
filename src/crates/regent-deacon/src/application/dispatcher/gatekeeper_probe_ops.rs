//! `gatekeeper.test` / `gatekeeper.bench` — the owner's connection test and
//! latency bench. Both send ONLY the canned connection-test request (no user
//! data), obey the kill switch, budget and rate limit, and run detached: a
//! slow route must never stall the serial RPC loop.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_gatekeeper::questions::connection_test;
use regent_gatekeeper::{BackendId, Decision, Failure, FallbackReason};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// Generous on purpose: this measures the route, it isn't a turn waiting on it.
const PROBE_DEADLINE: Duration = Duration::from_secs(8);
const MAX_BENCH: u64 = 200;

fn outcome_json(result: &Result<Decision, Failure>) -> Value {
    match result {
        Ok(d) => json!({
            "ok": true, "backend": d.backend, "model_requested": d.model_requested,
            "model_answered": d.model_answered, "latency_ms": d.latency_ms,
            "cost_usd": d.cost_usd, "answers": d.answers,
        }),
        Err(f) => json!({"ok": false, "reason": f.reason, "detail": f.detail}),
    }
}

/// Nearest-rank percentile of sorted samples.
fn percentile(sorted: &[u32], p: f64) -> Option<u32> {
    let n = sorted.len();
    (n > 0).then(|| sorted[((p * n as f64).ceil() as usize).clamp(1, n) - 1])
}

impl Dispatcher {
    fn probe_target(&self, params: &Value) -> Result<Option<BackendId>, String> {
        match params.get("backend") {
            None | Some(Value::Null) => Ok(None),
            Some(v) => serde_json::from_value(v.clone())
                .map(Some)
                .map_err(|_| "backend must be openrouter, typesafe or local".to_owned()),
        }
    }

    pub(super) fn gatekeeper_test(&self, req: RpcRequest) {
        let Some(runtime) = self.gatekeeper.clone() else {
            return self.send(err_response(
                req.id,
                -32000,
                "the Gatekeeper layer is not wired",
            ));
        };
        let only = match self.probe_target(&req.params) {
            Ok(only) => only,
            Err(e) => return self.send(err_response(req.id, -32602, e)),
        };
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let result = runtime
                .gatekeeper()
                .probe(
                    only,
                    connection_test::state(),
                    &connection_test::questions(),
                    PROBE_DEADLINE,
                    &CancellationToken::new(),
                )
                .await;
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, outcome_json(&result))) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn gatekeeper_bench(&self, req: RpcRequest) {
        let (Some(runtime), Some(cfg)) = (self.gatekeeper.clone(), self.config_snapshot()) else {
            return self.send(err_response(
                req.id,
                -32000,
                "the Gatekeeper layer is not wired",
            ));
        };
        let n = req
            .params
            .get("n")
            .and_then(Value::as_u64)
            .unwrap_or(20)
            .clamp(1, MAX_BENCH);
        let targets: Vec<BackendId> = match self.probe_target(&req.params) {
            Ok(Some(id)) => vec![id],
            Ok(None) => cfg.gatekeeper.backends.iter().map(|b| b.kind).collect(),
            Err(e) => return self.send(err_response(req.id, -32602, e)),
        };
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let (state, questions) = (connection_test::state(), connection_test::questions());
            let mut report = Vec::new();
            for id in targets {
                let (mut latencies, mut failures, mut cost) = (Vec::new(), BTreeMap::new(), 0.0);
                let mut model_answered = None;
                for _ in 0..n {
                    let result = runtime
                        .gatekeeper()
                        .probe(
                            Some(id),
                            state.clone(),
                            &questions,
                            PROBE_DEADLINE,
                            &CancellationToken::new(),
                        )
                        .await;
                    match result {
                        Ok(d) => {
                            latencies.push(d.latency_ms);
                            cost += d.cost_usd;
                            model_answered = Some(d.model_answered);
                        }
                        Err(f) => *failures.entry(f.reason.as_str()).or_insert(0_u32) += 1,
                    }
                    // Over budget or switched off: stop, don't hammer the gate.
                    if failures.contains_key(FallbackReason::Budget.as_str())
                        || failures.contains_key(FallbackReason::Off.as_str())
                    {
                        break;
                    }
                }
                latencies.sort_unstable();
                report.push(json!({
                    "backend": id, "calls": latencies.len() + failures.values().sum::<u32>() as usize,
                    "ok": latencies.len(), "failures": failures, "model_answered": model_answered,
                    "p50_ms": percentile(&latencies, 0.50), "p95_ms": percentile(&latencies, 0.95),
                    "cost_usd": cost,
                }));
            }
            let body = ok_response(req.id, json!({"n": n, "backends": report}));
            if let Ok(line) = serde_json::to_string(&body) {
                out_tx.send(line).ok();
            }
        });
    }
}
