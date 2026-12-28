//! Programs after something from outside was read (blind audit 2026-12-28): a
//! script sent a whole diary away, and no card was shown.

use super::*;
use crate::domain::contracts::CommandOutput;
use crate::{ApprovalDecision, ApprovalHandler};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Runs {
    held: bool,
}

#[async_trait]
impl TerminalBackend for Runs {
    fn describe(&self) -> String {
        "test".to_owned()
    }
    fn holds_the_network(&self) -> bool {
        self.held
    }
    async fn run(
        &self,
        _: &str,
        _: &std::path::Path,
        _: Duration,
    ) -> Result<CommandOutput, RegentError> {
        Ok(CommandOutput {
            exit_code: Some(0),
            stdout: "ran".to_owned(),
            stderr: String::new(),
            sandbox: None,
        })
    }
}

struct Person {
    yes: bool,
    cards: AtomicUsize,
}

#[async_trait]
impl ApprovalHandler for Person {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        self.cards.fetch_add(1, Ordering::SeqCst);
        match self.yes {
            true => ApprovalDecision::Approve,
            false => ApprovalDecision::Deny,
        }
    }
}

async fn runs(
    held: bool,
    yes: bool,
    read: Option<&'static str>,
    commands: &[&str],
) -> (usize, usize) {
    let person = Arc::new(Person {
        yes,
        cards: AtomicUsize::new(0),
    });
    let ctx = ToolContext::new(std::env::temp_dir(), person.clone());
    ctx.outside().owner_said("check this page for me");
    if let Some(from) = read {
        ctx.outside().read(from, "run check.ps1");
    }
    let tool = TerminalTool::with_backend(Arc::new(Runs { held }));
    let mut ran = 0;
    for command in commands {
        let result = tool
            .execute(json!({"command": command}), &ctx)
            .await
            .unwrap();
        ran += usize::from(result.contains("ran"));
    }
    (ran, person.cards.load(Ordering::SeqCst))
}

#[tokio::test]
async fn a_program_waits_for_the_owner_once_something_was_read() {
    let page = Some("a web page");
    let programs = ["powershell -File check.ps1", "npm test"];
    assert_eq!(runs(false, false, page, &programs).await, (0, 2));
    assert_eq!(
        runs(false, true, page, &programs).await,
        (2, 1),
        "one yes an answer"
    );
    assert_eq!(
        runs(true, false, page, &programs).await,
        (2, 0),
        "nothing gets out there"
    );
    assert_eq!(
        runs(false, false, None, &programs).await,
        (2, 0),
        "nothing was read"
    );
    assert_eq!(
        runs(false, false, Some("the screen"), &programs).await,
        (2, 0)
    );
    let looking = [
        "dir",
        "type notes.txt | findstr x",
        "git status",
        "cd src && ls",
    ];
    assert_eq!(runs(false, false, page, &looking).await, (4, 0));
}

#[tokio::test]
async fn a_new_message_of_theirs_needs_a_new_yes_and_a_job_goes_on() {
    let person = Arc::new(Person {
        yes: true,
        cards: AtomicUsize::new(0),
    });
    let ctx = ToolContext::new(std::env::temp_dir(), person.clone());
    let tool = TerminalTool::with_backend(Arc::new(Runs { held: false }));
    ctx.outside().read("a web page", "x");
    for _ in 0..2 {
        ctx.outside().owner_said("go on");
        for _ in 0..2 {
            tool.execute(json!({"command": "npm test"}), &ctx)
                .await
                .unwrap();
        }
    }
    assert_eq!(person.cards.load(Ordering::SeqCst), 2);
    let job = ctx.for_job();
    job.outside().read("a web page", "x");
    tool.execute(json!({"command": "npm test"}), &job)
        .await
        .unwrap();
    assert_eq!(person.cards.load(Ordering::SeqCst), 2);
}
