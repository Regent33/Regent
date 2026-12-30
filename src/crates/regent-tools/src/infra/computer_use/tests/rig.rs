//! The whole tool with a fake computer behind it and a window in front that a
//! test can swap; shared by the tests of several actions in a row.
use super::fakes::{FakeEyes, RecBackend};
use super::foreground::{Front, Thing};
use super::*;
use crate::domain::contracts::{AllowAll, ApprovalHandler};
use crate::domain::irreversible::Focus;
use crate::domain::pointing::Rect;
use crate::domain::steps::Steps;
use crate::domain::windows::Found;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

/// The window in front, as a test says it is.
pub(super) struct FakeFront {
    pub(super) process: Option<&'static str>,
    pub(super) holds: Option<bool>,
}

#[async_trait]
impl Front for FakeFront {
    fn window(&self) -> isize {
        1
    }
    fn process(&self) -> Option<String> {
        self.process.map(str::to_owned)
    }
    fn holds_point(&self, _: i32, _: i32) -> Option<bool> {
        self.holds
    }
}

pub(super) const CALM: FakeFront = FakeFront {
    process: Some("notepad"),
    holds: Some(true),
};

/// The window in front, and what there is to find out about it.
#[derive(Default)]
pub(super) struct Desk {
    pub(super) window: AtomicIsize,
    pub(super) title: Mutex<String>,
    pub(super) thing: Mutex<Option<Thing>>,
    pub(super) focus: Mutex<Option<Focus>>,
    /// The box with the keyboard, and where it is.
    pub(super) keyboard: Mutex<Option<(String, Rect)>>,
    /// What that box offers.
    pub(super) offers: Mutex<Option<Vec<String>>>,
    /// What stands before the caret.
    pub(super) written: Mutex<Option<String>>,
    /// The button there has its menu open.
    pub(super) open_there: AtomicBool,
    /// Where the user's own mouse is.
    pub(super) mouse: Mutex<Option<(i32, i32)>>,
    /// The open windows, by what they are called.
    pub(super) open: Mutex<Vec<(&'static str, Found)>>,
}

#[async_trait]
impl Front for Desk {
    fn window(&self) -> isize {
        self.window.load(Ordering::SeqCst)
    }
    fn process(&self) -> Option<String> {
        Some(if self.window() == 1 { "form" } else { "mail" }.into())
    }
    fn holds_point(&self, _: i32, _: i32) -> Option<bool> {
        Some(true)
    }
    fn mouse(&self) -> Option<(i32, i32)> {
        *self.mouse.lock().unwrap()
    }
    fn title(&self, _: isize) -> String {
        self.title.lock().unwrap().clone()
    }
    fn find_window(&self, name: Option<&str>, _: windows::For) -> Result<Found, String> {
        let open = self.open.lock().unwrap();
        match name {
            None => Ok(Found::window(self.window())),
            Some(name) => open
                .iter()
                .find_map(|(called, found)| (*called == name).then_some(*found))
                .ok_or_else(|| format!("no open window is called {name:?}")),
        }
    }
    async fn thing_at(&self, _: i32, _: i32) -> Option<Thing> {
        self.thing.lock().unwrap().clone()
    }
    async fn is_open(&self, _: i32, _: i32) -> bool {
        self.open_there.load(Ordering::SeqCst)
    }
    async fn focus(&self) -> Option<Focus> {
        self.focus.lock().unwrap().clone()
    }
    async fn keyboard(&self) -> Option<(String, Rect)> {
        self.keyboard.lock().unwrap().clone()
    }
    async fn offers(&self) -> Option<Vec<String>> {
        self.offers.lock().unwrap().clone()
    }
    async fn written(&self, _: usize) -> Option<String> {
        self.written.lock().unwrap().clone()
    }
    async fn choose(&self, words: &str) -> Result<(), String> {
        match self.written.lock().unwrap().as_deref() {
            Some(text) if text.contains(words) => Ok(()),
            _ => Err(format!("no text box says {words:?}")),
        }
    }
}

pub(super) struct Rig {
    tool: ComputerUseTool,
    pub(super) backend: Arc<RecBackend>,
    pub(super) eyes: Arc<FakeEyes>,
    pub(super) desk: Arc<Desk>,
    pub(super) user: Arc<dyn ApprovalHandler>,
    dir: tempfile::TempDir,
}

impl Rig {
    /// Window 1 is in front and everything is allowed.
    pub(super) fn new(eyes: FakeEyes) -> Self {
        let (backend, eyes) = (Arc::new(RecBackend::default()), Arc::new(eyes));
        let desk = Arc::new(Desk::default());
        desk.window.store(1, Ordering::SeqCst);
        let mut tool = ComputerUseTool::new(backend.clone(), eyes.clone());
        tool.share_marker = None;
        tool.front = desk.clone();
        tool.practice = || false;
        Self {
            tool,
            backend,
            eyes,
            desk,
            user: Arc::new(AllowAll),
            dir: tempfile::tempdir().unwrap(),
        }
    }
    pub(super) fn practise(&mut self) {
        self.tool.practice = || true;
    }
    pub(super) fn ctx(&self) -> ToolContext {
        ToolContext::new(std::env::temp_dir(), self.user.clone())
            .with_scratch_dir(self.dir.path().into())
    }
    pub(super) async fn act(&self, args: &str, steps: &Steps) -> Value {
        self.run(args, &self.ctx().with_steps(steps.clone())).await
    }
    pub(super) async fn run(&self, args: &str, ctx: &ToolContext) -> Value {
        let args = serde_json::from_str(args).unwrap();
        serde_json::from_str(&self.tool.asked(args, ctx).await.unwrap()).unwrap()
    }
    /// The last action sent to the computer, forgotten once asked.
    pub(super) fn sent(&self) -> Option<Action> {
        self.backend.last.lock().unwrap().take()
    }
    pub(super) fn reads(&self) -> u64 {
        self.eyes.reads.load(Ordering::SeqCst)
    }
}
