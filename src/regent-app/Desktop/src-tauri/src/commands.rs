//! The single IPC seam. The webview has no shell/fs/http capability — every
//! backend action is a validated JSON-RPC request forwarded to the deacon here.

use crate::deacon::{regent_home, wall_clock_now, DeaconState};
use crate::diagnostics;
use serde_json::Value;
use std::time::Duration;
use tauri::{AppHandle, State};

/// Methods are `namespace.method`, lowercase ASCII + underscores, exactly one
/// dot — the deacon dispatcher's contract (`^[a-z_]+\.[a-z_]+$`), save for the
/// engine's `version`. Reject anything else at the boundary before it reaches
/// the pipe.
fn valid_method(method: &str) -> bool {
    if method == "version" {
        return true;
    }
    let Some((ns, name)) = method.split_once('.') else {
        return false;
    };
    let segment_ok =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
    segment_ok(ns) && segment_ok(name)
}

/// Turn-length methods resolve their JSON-RPC response only when the whole
/// agentic turn ends — give them the deacon's 600s stall ceiling plus slack.
/// Everything else is request/response and keeps the tight default.
fn request_timeout(method: &str, params: &Value) -> Duration {
    let text = params.get("text").and_then(Value::as_str);
    match method {
        // `/goal` answers after its last turn, and takes up to ten.
        "prompt.submit" if text.is_some_and(|t| t.trim_start().starts_with("/goal")) => {
            Duration::from_secs(10 * 630)
        }
        // `git.push` joins these: a push over a slow link (or one waiting on a
        // credential helper / SSH agent prompt) can easily outlast 30s.
        // `library.add` waits for a model to write the pages, `library.check`
        // for one to compare them. The first git in a folder prepares its
        // sandbox, which looks at every file there: 35s for 45,000 files.
        "prompt.submit" | "code.plan" | "code.start" | "mom.run" | "git.push" | "git.status"
        | "git.diff" | "git.commit" | "library.add" | "library.check" => Duration::from_secs(630),
        "session.aside" => Duration::from_secs(90),
        // The model writes the summary.
        "session.compact" => Duration::from_secs(330),
        _ => Duration::from_secs(30),
    }
}

/// Forward a validated request to the deacon and return its raw JSON-RPC
/// response. Errors come back as strings; presentation formats them later. A
/// dead or never-started deacon is respawned (single-flighted) before the
/// request, so the front-end "Retry" action recovers instead of re-hitting a
/// dead pipe.
#[tauri::command]
pub async fn deacon_request(
    app: AppHandle,
    state: State<'_, DeaconState>,
    method: String,
    params: Value,
) -> Result<Value, String> {
    if !valid_method(&method) {
        return Err(format!("invalid method: {method}"));
    }
    if !params.is_object() {
        return Err("params must be a JSON object".into());
    }
    let rpc = state.client_or_respawn(&app).await?;
    let timeout = request_timeout(&method, &params);
    rpc.request_with_timeout(&method, params, timeout).await
}

/// Settings, About: save the report file for a bug report; answers its path.
#[tauri::command]
pub async fn save_report() -> Result<String, String> {
    let webview = tauri::webview_version().unwrap_or_else(|_| "unknown".into());
    diagnostics::save(&regent_home(), &webview, &wall_clock_now())
        .map(|path| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::{request_timeout, valid_method};
    use serde_json::json;

    /// Cut off at 30 s, the owner pays for an answer nobody sees.
    #[test]
    fn a_model_s_answer_is_waited_for() {
        for method in ["library.add", "library.check"] {
            assert!(request_timeout(method, &json!({})).as_secs() > 600);
        }
        assert!(request_timeout("session.compact", &json!({})).as_secs() > 300);
    }

    /// The first look at a folder of 45,000 files took 35 s.
    #[test]
    fn git_may_take_its_time_in_a_big_folder() {
        for method in ["git.status", "git.diff", "git.commit", "git.push"] {
            assert!(request_timeout(method, &json!({})).as_secs() > 300);
        }
    }

    #[test]
    fn accepts_namespaced_methods_only() {
        assert!(valid_method("status.get"));
        assert!(valid_method("version")); // the engine's own
        assert!(valid_method("code.plan"));
        assert!(valid_method("sessions.list"));
        assert!(!valid_method("statusget")); // no dot
        assert!(!valid_method("status.")); // empty method
        assert!(!valid_method(".get")); // empty namespace
        assert!(!valid_method("a.b.c")); // two dots
        assert!(!valid_method("Status.Get")); // uppercase
        assert!(!valid_method("status.get-all")); // hyphen
    }
}
