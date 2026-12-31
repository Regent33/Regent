//! What the jobs are doing that a call began. The App asks every few seconds
//! while a call is open, and after it as long as one is at work.

use super::call::valid_token;
use super::{AppState, err};
use crate::infra::deacon::DeaconRpc;
use crate::infra::spawn::{call_model_from, regent_home};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

pub(super) async fn call_jobs(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    // Asking doesn't start an engine: without one no job of a call is at work.
    let agent = state.deacon.read().await.clone();
    let jobs = match agent.filter(|agent| !agent.is_dead()) {
        Some(agent) => {
            follow(&agent, &regent_home()).await;
            agent.jobs().await
        }
        None => Vec::new(),
    };
    Json(json!({ "jobs": jobs })).into_response()
}

/// A model picked in the App while a job works reaches it with its next step. A
/// call's engine is told its model with each sentence, and nobody speaks while a
/// job of half an hour works (owner, 2026-12-31).
async fn follow(agent: &DeaconRpc, home: &Path) {
    if let Some(model) = call_model_from(home)
        && let Err(error) = agent.sync_model(&model).await
    {
        eprintln!("[model] a job goes on with the one before: {error}");
    }
}

#[cfg(test)]
mod tests {
    use crate::infra::deacon::fake;
    use crate::infra::http::tests::{app, req};
    use axum::body::Body;
    use axum::http::StatusCode;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    async fn ask(app: axum::Router, token: &str) -> (StatusCode, Value) {
        let asked = req("POST", "/call/jobs").header("x-call-token", token);
        let reply = app.oneshot(asked.body(Body::empty()).unwrap()).await;
        let reply = reply.unwrap();
        let status = reply.status();
        let body = axum::body::to_bytes(reply.into_body(), 1 << 16).await;
        (
            status,
            serde_json::from_slice(&body.unwrap()).unwrap_or_default(),
        )
    }

    #[tokio::test]
    async fn a_model_picked_while_a_job_works_reaches_it() {
        let home = tempfile::tempdir().unwrap();
        let (rpc, mut seen) = fake::deacon();
        super::follow(&rpc, home.path()).await;
        assert!(seen.try_recv().is_err(), "nothing was picked");
        let config = "agents_defaults:\n  primary: { provider: chatgpt, model: gpt-6.3-astra }\n";
        std::fs::write(home.path().join("config.yaml"), config).unwrap();
        super::follow(&rpc, home.path()).await;
        assert_eq!(seen.recv().await.as_deref(), Some("model.get"));
        assert_eq!(seen.recv().await.as_deref(), Some("model.set"));
        // Told once, not with every look.
        super::follow(&rpc, home.path()).await;
        assert!(seen.try_recv().is_err());
    }

    #[tokio::test]
    async fn a_call_hears_of_its_own_jobs_and_of_no_others() {
        let (app, state) = app();
        assert_eq!(ask(app.clone(), "no").await.0, StatusCode::UNAUTHORIZED);
        assert_eq!(ask(app.clone(), "sekrit").await.1, json!({"jobs": []}));
        let (rpc, _seen) = fake::deacon();
        rpc.begin_session().await.unwrap(); // s1, whose job the fake lists
        *state.deacon.write().await = Some(rpc);
        let (_, said) = ask(app, "sekrit").await;
        let jobs = said["jobs"].as_array().unwrap();
        assert_eq!(jobs.len(), 1, "{said}");
        assert_eq!(jobs[0]["label"], "The tower");
        assert_eq!(jobs[0]["doing"], "blender__look");
        assert_eq!(jobs[0]["question"]["id"], "approve-1");
    }
}
