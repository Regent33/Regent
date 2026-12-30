//! Test rig for `rea_setup`: a scripted command runner in place of npm, and
//! an approver that records what it was asked.

use super::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use std::collections::VecDeque;
use std::sync::Mutex;

pub(super) type Call = (String, Vec<String>, Duration);

pub(super) struct Fake {
    pub(super) on_path: Vec<&'static str>,
    pub(super) replies: Mutex<VecDeque<Result<Output, String>>>,
    pub(super) calls: Mutex<Vec<Call>>,
}

impl Fake {
    pub(super) fn new(replies: Vec<Result<Output, String>>) -> Arc<Self> {
        Arc::new(Self {
            on_path: vec!["node", "npm"],
            replies: Mutex::new(replies.into()),
            calls: Mutex::default(),
        })
    }

    pub(super) fn without(missing: &str, replies: Vec<Result<Output, String>>) -> Arc<Self> {
        let mut fake = Arc::try_unwrap(Self::new(replies)).ok().unwrap();
        fake.on_path.retain(|p| *p != missing);
        Arc::new(fake)
    }

    pub(super) fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl CommandRunner for Fake {
    fn on_path(&self, program: &str) -> bool {
        self.on_path.contains(&program)
    }

    async fn run(
        &self,
        program: &str,
        args: &[String],
        timeout: Duration,
    ) -> Result<Output, String> {
        self.calls
            .lock()
            .unwrap()
            .push((program.to_owned(), args.to_vec(), timeout));
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err("no more scripted replies".into()))
    }
}

pub(super) fn out(stdout: &str) -> Result<Output, String> {
    Ok(Output {
        success: true,
        stdout: stdout.to_owned(),
        stderr: String::new(),
    })
}

pub(super) fn failed(stderr: &str) -> Result<Output, String> {
    Ok(Output {
        success: false,
        stdout: String::new(),
        stderr: stderr.to_owned(),
    })
}

pub(super) struct Approver {
    pub(super) answer: ApprovalDecision,
    pub(super) asked: Mutex<Vec<(String, String, String)>>,
}

impl Approver {
    pub(super) fn new(answer: ApprovalDecision) -> Arc<Self> {
        Arc::new(Self {
            answer,
            asked: Mutex::default(),
        })
    }
}

#[async_trait]
impl ApprovalHandler for Approver {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.asked
            .lock()
            .unwrap()
            .push((tool.into(), action.into(), reason.into()));
        self.answer.clone()
    }
}

pub(super) struct Rig {
    pub(super) home: tempfile::TempDir,
    pub(super) fake: Arc<Fake>,
    pub(super) approver: Arc<Approver>,
    pub(super) ctx: ToolContext,
    pub(super) tool: ReaSetupTool,
}

pub(super) fn rig(fake: Arc<Fake>, answer: ApprovalDecision) -> Rig {
    let home = tempfile::tempdir().unwrap();
    let approver = Approver::new(answer);
    let ctx = ToolContext::new(home.path().to_path_buf(), approver.clone())
        .with_regent_home(home.path().to_path_buf());
    let tool = ReaSetupTool::new(fake.clone());
    Rig {
        home,
        fake,
        approver,
        ctx,
        tool,
    }
}

impl Rig {
    pub(super) async fn run(&self) -> Value {
        let text = self.tool.execute(json!({}), &self.ctx).await.unwrap();
        serde_json::from_str(&text).unwrap()
    }

    pub(super) fn prefix(&self) -> PathBuf {
        self.home.path().join("tools").join("rea")
    }

    pub(super) fn cli(&self) -> PathBuf {
        self.prefix()
            .join("node_modules")
            .join(".bin")
            .join(CLI_FILE)
    }

    pub(super) fn install_cli(&self) {
        std::fs::create_dir_all(self.cli().parent().unwrap()).unwrap();
        std::fs::write(self.cli(), "stub").unwrap();
    }

    pub(super) fn arg_strs(&self, call: usize) -> Vec<String> {
        self.fake.calls()[call].1.clone()
    }
}

pub(super) fn view_args() -> Vec<String> {
    ["view", "rea-agents", "dist-tags.latest"]
        .map(String::from)
        .to_vec()
}
