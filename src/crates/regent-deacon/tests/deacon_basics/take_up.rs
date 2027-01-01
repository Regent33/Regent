//! A job goes on by itself after Regent was closed, or when the plan's limit is
//! over, and only where the owner switched that on (ADR-065).

use crate::helpers::{ScriptedProvider, make_session_manager};
use crate::worker_rig::working;
use async_trait::async_trait;
use regent_deacon::{DeaconConfig, SessionManager, Takes, spawn_take_up};
use regent_jobs::JobLimits;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::domain::job_entities::JobRow;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::watch;

/// Finishes whatever it is asked, and keeps the question.
#[derive(Default)]
struct Finisher(Mutex<Vec<ChatRequest>>);

#[async_trait]
impl ChatProvider for Finisher {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        if req.system.contains("You check whether a goal has been met") {
            return Ok(ScriptedProvider::text_reply("MET: both halves are there"));
        }
        self.0.lock().unwrap().push(req.clone());
        Ok(ScriptedProvider::text_reply("both halves"))
    }

    fn model(&self) -> &str {
        "scripted"
    }
}

/// A job that was half done when Regent was closed; its number.
async fn cut_off(dir: &TempDir) -> String {
    let half = ScriptedProvider::with(vec![ScriptedProvider::text_reply("the first half")]);
    let (closed, _rx) = make_session_manager(dir, half);
    let jobs = closed.jobs();
    let limits = JobLimits {
        max_attempts: 10,
        timeout_secs: Some(3_600),
    };
    let (job, _) = jobs
        .claim("background", "halves", "make two halves", limits)
        .unwrap();
    jobs.start(&job, None).unwrap();
    jobs.progress(&job, 7, "write_file first.txt");
    let begun = closed.run_detached_task("make two halves", None, None, async |session| {
        jobs.attach_session(&job, session.as_str());
    });
    begun.await.unwrap();
    // It was at work a moment ago, and nobody is there to say so any more.
    jobs.recover_abandoned(-1.0);
    assert_eq!(jobs.find(&job).unwrap().state, "interrupted");
    job
}

type Settings = watch::Sender<Arc<DeaconConfig>>;

/// Keep what it gives back: the loop ends when nobody can change it any more.
fn with_the_switch(on: bool, takes: Takes, sessions: &Arc<SessionManager>) -> Settings {
    let mut config = DeaconConfig::default();
    config.tools.jobs_go_on = on;
    let config = watch::Sender::new(Arc::new(config));
    spawn_take_up(Arc::clone(sessions), config.subscribe(), takes);
    config
}
async fn ended(sessions: &Arc<SessionManager>, job: &str) -> JobRow {
    for _ in 0..200 {
        let row = sessions.jobs().find(job).unwrap();
        if !["running", "interrupted"].contains(&&*row.state) {
            return row;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{:?}", sessions.jobs().find(job));
}

#[tokio::test]
async fn a_job_goes_on_where_it_was_when_regent_opens_again() {
    let dir = TempDir::new().unwrap();
    let job = cut_off(&dir).await;
    let model = Arc::<Finisher>::default();
    let (sessions, _rx) = make_session_manager(&dir, Arc::clone(&model) as _);
    let _on = with_the_switch(true, Takes::Due, &sessions);

    let row = ended(&sessions, &job).await;
    assert_eq!((&*row.state, row.attempts), ("succeeded", 2), "{row:?}");
    assert_eq!(row.result.as_deref(), Some("both halves"));
    assert!(row.step >= 7, "it counts on, and not from 0: {}", row.step);
    let asked = model.0.lock().unwrap();
    let said = format!("{:?}", asked[0].messages);
    assert!(said.contains("the first half"), "it forgot: {said}");
    assert!(said.contains("Regent was closed"), "{said}");
    // Still a job, and not a chat: nobody is there to be asked.
    let tools: Vec<_> = asked[0].tools.iter().map(|tool| &*tool.name).collect();
    assert!(!tools.contains(&"ask_user"), "{tools:?}");
}

/// It spends with nobody there, so off means off; and an engine that ends with
/// its command would only cut it off again.
#[tokio::test]
async fn it_waits_for_the_owner_unless_they_switched_it_on() {
    for (on, takes) in [(false, Takes::Due), (true, Takes::ItsOwn)] {
        let dir = TempDir::new().unwrap();
        let job = cut_off(&dir).await;
        let model = Arc::<Finisher>::default();
        let (sessions, _rx) = make_session_manager(&dir, Arc::clone(&model) as _);
        let _switch = with_the_switch(on, takes, &sessions);
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(sessions.jobs().find(&job).unwrap().state, "interrupted");
        assert!(model.0.lock().unwrap().is_empty());
    }
}

/// The plan's limit ended a job that had hours of work behind it.
#[tokio::test(start_paused = true)]
async fn a_job_waits_until_the_plan_has_room_again() {
    for on in [true, false] {
        let rig = working(vec![ScriptedProvider::text_reply("the tower stands")]).await;
        rig.will_be_checked(&["MET: it stands"]);
        let _switch = with_the_switch(on, Takes::Due, &rig.sm);
        tokio::time::sleep(Duration::from_secs(1)).await;
        let body = r#"{"error":{"code":"subscription_sharing_usage_limit"}}"#;
        *rig.model.refused.lock().unwrap() = Some(ProviderError::Api {
            status: 402,
            body: body.into(),
        });
        rig.go(2);
        tokio::time::sleep(Duration::from_secs(60)).await;
        let job = || rig.sm.jobs().find(&rig.job).unwrap();
        if !on {
            assert_eq!(job().state, "failed");
            continue;
        }
        assert_eq!(job().state, "running");
        let says = job().last_activity.unwrap();
        assert_eq!(says, "waits for the model, asks again in 30 minutes");
        tokio::time::sleep(Duration::from_secs(31 * 60)).await;
        assert_eq!(job().state, "succeeded");
        assert_eq!(job().result.as_deref(), Some("the tower stands"));
    }
}
