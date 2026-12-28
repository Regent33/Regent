//! A backend that records, and eyes that can be told what they see; shared by
//! the look and aim tests.
use super::*;
use crate::domain::named::{Kind, Named, Sight, same};
use crate::domain::pointing::{Candidate, Rect};
use crate::domain::pressable::Thing;
use crate::domain::reading::Word;
use crate::infra::screen::capture::{Frame, MonitorShot};
use async_trait::async_trait;
use regent_kernel::RegentError;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

/// Does nothing but remember the last action it was given.
#[derive(Default)]
pub(super) struct RecBackend {
    pub(super) last: Mutex<Option<Action>>,
    pub(super) all: Mutex<Vec<Action>>,
    /// Takes ten seconds over each action.
    pub(super) slow: AtomicBool,
}

#[async_trait]
impl ComputerBackend for RecBackend {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        if self.slow.load(Ordering::SeqCst) {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
        self.all.lock().unwrap().push(action.clone());
        *self.last.lock().unwrap() = Some(action.clone());
        Ok(ActOutput {
            note: "done".into(),
            image_path: None,
        })
    }
}

/// Takes a screenshot to a file that already exists: a backend's own capture.
pub(super) struct ShotBackend(pub(super) String);

#[async_trait]
impl ComputerBackend for ShotBackend {
    async fn act(&self, _: &Action) -> Result<ActOutput, RegentError> {
        Ok(ActOutput {
            note: "captured".into(),
            image_path: Some(self.0.clone()),
        })
    }
}

/// A screen that repaints every 150 ms for `busy_ms` after it was made (a
/// spinner, then the page), and holds still after.
pub(super) struct FakeEyes {
    pub(super) born: Instant,
    pub(super) busy_ms: u64,
    pub(super) frames_work: bool,
    pub(super) capture_works: bool,
    /// The one thing in front that has the name asked for.
    pub(super) one: Option<Named>,
    /// The words written on the screen.
    pub(super) words: Vec<Word>,
    /// What can be pressed in front.
    pub(super) pressable: Vec<Thing>,
    /// What UI Automation finds, whatever it is asked.
    pub(super) found: Vec<Candidate>,
    /// What the grounding model answers.
    pub(super) grounds: Result<String, String>,
    pub(super) says: Result<String, String>,
    pub(super) reads: AtomicU64,
    /// How many times the screen was sampled for the settle wait.
    pub(super) frames: AtomicU64,
    /// Regent's own cursor flies over the window, unless it is kept out.
    pub(super) own_cursor: bool,
    pub(super) hiding: Arc<AtomicBool>,
    /// Those of them that can't be taken: no window is in front for a moment.
    pub(super) blind: std::ops::Range<u64>,
    /// When the (last) read happened, ms after `born`.
    pub(super) read_at_ms: AtomicU64,
    /// The last image and question vision was given.
    pub(super) last_read: Mutex<Option<(String, String)>>,
    /// The monitor the capture reports: where it is on the desktop.
    pub(super) bounds: Rect,
    /// How many monitors there are; the cursor is on the first.
    pub(super) screens: u32,
    /// Where the window in front is centred, when it can be told.
    pub(super) front: Option<(i32, i32)>,
}

impl FakeEyes {
    pub(super) fn new() -> Self {
        Self {
            born: Instant::now(),
            busy_ms: 0,
            frames_work: true,
            capture_works: true,
            one: None,
            words: Vec::new(),
            found: Vec::new(),
            pressable: Vec::new(),
            grounds: Err("no grounding".into()),
            says: Ok("the Next page".into()),
            reads: AtomicU64::new(0),
            frames: AtomicU64::new(0),
            own_cursor: false,
            hiding: Arc::default(),
            blind: 0..0,
            read_at_ms: AtomicU64::new(0),
            last_read: Mutex::new(None),
            bounds: Rect {
                x: 0,
                y: 0,
                width: 2560,
                height: 1600,
            },
            screens: 1,
            front: None,
        }
    }

    pub(super) fn shot(&self) -> MonitorShot {
        MonitorShot {
            index: 1,
            is_cursor_screen: true,
            bounds: self.bounds,
            jpeg: vec![0xFF, 0xD8, 0xFF],
            width: 1600,
            height: 1000,
        }
    }
}

#[async_trait]
impl Eyes for FakeEyes {
    async fn find(&self, _: &str) -> Vec<Candidate> {
        self.found.clone()
    }
    async fn the_one(&self, name: &str) -> Sight<Named> {
        let one = self.one.clone().filter(|one| same(&one.name) == same(name));
        one.map_or(Sight::Nothing, Sight::One)
    }
    async fn pressable(&self) -> Vec<Thing> {
        self.pressable.clone()
    }
    async fn words(&self, _: Option<u64>) -> Vec<Word> {
        self.words.clone()
    }
    fn cursor(&self) -> Option<(i32, i32)> {
        None
    }
    fn front_point(&self) -> Option<(i32, i32)> {
        self.front
    }
    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        self.capture_at(1366).await
    }
    async fn capture_at(&self, _: u32) -> Result<Vec<MonitorShot>, String> {
        if !self.capture_works {
            return Err("no display".into());
        }
        let shot = |index| MonitorShot {
            index,
            is_cursor_screen: index == 1,
            jpeg: vec![0xFF, 0xD8, 0xFF, index as u8],
            ..self.shot()
        };
        Ok((1..=self.screens).map(shot).collect())
    }
    async fn ground(
        &self,
        _: &MonitorShot,
        _: &str,
        _: Option<&str>,
        _: &ToolContext,
    ) -> Result<String, String> {
        self.grounds.clone()
    }
    async fn hide_popups(&self) -> Box<dyn Send> {
        self.hiding.store(true, Ordering::SeqCst);
        Box::new(Shows(self.hiding.clone()))
    }
    async fn frame(&self) -> Result<Frame, String> {
        let nth = self.frames.fetch_add(1, Ordering::SeqCst);
        if !self.frames_work || self.blind.contains(&nth) {
            return Err("no frames".into());
        }
        // While it is busy no two pictures are the same.
        let busy = (self.born.elapsed().as_millis() as u64) < self.busy_ms;
        let mut step = if busy { nth % 5 + 1 } else { 0 };
        if self.own_cursor && !self.hiding.load(Ordering::SeqCst) {
            step += nth % 2;
        }
        Ok(Frame {
            width: 8,
            luma: vec![(step * 40) as u8; 64],
        })
    }
    async fn read(&self, image: &str, question: &str, _: &ToolContext) -> Result<String, String> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.read_at_ms
            .store(self.born.elapsed().as_millis() as u64, Ordering::SeqCst);
        *self.last_read.lock().unwrap() = Some((image.to_owned(), question.to_owned()));
        self.says.clone()
    }
}

struct Shows(Arc<AtomicBool>);
impl Drop for Shows {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// A control UI Automation finds, its middle at (2000, 900).
pub(super) fn next_button() -> Vec<Candidate> {
    vec![Candidate {
        name: "Next".into(),
        rect: Rect {
            x: 1950,
            y: 880,
            width: 100,
            height: 40,
        },
    }]
}

/// The one button called `name` in front, its middle at (400, 320).
pub(super) fn button(name: &str) -> Option<Named> {
    let rect = Rect {
        x: 350,
        y: 300,
        width: 100,
        height: 40,
    };
    Some(Named {
        name: name.into(),
        rect,
        kind: Kind::Control,
        enabled: true,
    })
}
