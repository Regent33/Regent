//! What this computer finds itself comes before a picture: by its name, or
//! where it is written, whichever is known first.
use super::*;
use crate::domain::contracts::DenyAll;
use crate::domain::named::{Kind, Named, Sight};
use crate::domain::pointing::{Candidate, Rect};
use crate::domain::reading::Word;
use crate::infra::screen::capture::MonitorShot;
use crate::infra::screen::surely::{HEAD_START, locate_surely};
use async_trait::async_trait;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use tokio::time::Instant;

#[derive(Default)]
struct Slow {
    /// What the window calls "Save", and how long it takes to say so.
    one: Option<Named>,
    after_ms: u64,
    /// There are two of that name.
    several: bool,
    /// How often "Save" is written in it.
    written: usize,
    pictures: AtomicU32,
}

fn place(x: i32) -> Rect {
    Rect {
        x,
        y: 40,
        width: 60,
        height: 20,
    }
}

#[async_trait]
impl Eyes for Slow {
    async fn find(&self, _: &str) -> Vec<Candidate> {
        Vec::new()
    }
    async fn the_one(&self, _: &str) -> Sight<Named> {
        tokio::time::sleep(Duration::from_millis(self.after_ms)).await;
        match &self.one {
            _ if self.several => Sight::Unclear,
            Some(one) => Sight::One(one.clone()),
            None => Sight::Nothing,
        }
    }
    fn cursor(&self) -> Option<(i32, i32)> {
        None
    }
    async fn words(&self, _: Option<u64>) -> Vec<Word> {
        let word = |line| Word {
            text: "Save".into(),
            rect: place(100 * line as i32),
            line,
            front: true,
        };
        (0..self.written).map(word).collect()
    }
    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        self.pictures.fetch_add(1, Ordering::SeqCst);
        Ok(vec![MonitorShot {
            index: 1,
            is_cursor_screen: true,
            bounds: Rect {
                x: 0,
                y: 0,
                width: 1000,
                height: 1000,
            },
            jpeg: Vec::new(),
            width: 1000,
            height: 1000,
        }])
    }
    async fn ground(
        &self,
        _: &MonitorShot,
        _: &str,
        _: Option<&str>,
        _: &ToolContext,
    ) -> Result<String, String> {
        tokio::time::sleep(Duration::from_secs(3)).await;
        Ok("[POINT:900,900:somewhere]".into())
    }
}

fn save(after_ms: u64) -> Slow {
    let one = Some(Named {
        name: "Save".into(),
        rect: place(500),
        kind: Kind::Control,
        enabled: true,
    });
    Slow {
        one,
        after_ms,
        ..Slow::default()
    }
}

/// How it was found, where, after how long, and with how many pictures.
async fn find(eyes: &Slow, target: &str) -> (&'static str, i32, u64, u32) {
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let began = Instant::now();
    let found = locate(eyes, target, Some("Save"), None, &ctx)
        .await
        .unwrap();
    let ms = began.elapsed().as_millis() as u64;
    (
        found.via,
        found.at.0,
        ms,
        eyes.pictures.load(Ordering::SeqCst),
    )
}

#[tokio::test(start_paused = true)]
async fn a_name_that_can_be_no_other_needs_no_picture() {
    assert_eq!(
        find(&save(40), "the Save button").await,
        ("uia", 530, 40, 0)
    );
}

#[tokio::test(start_paused = true)]
async fn a_slow_window_is_overtaken_by_what_is_written_in_it() {
    let eyes = Slow {
        written: 1,
        ..save(900)
    };
    let (via, x, ms, pictures) = find(&eyes, "the Save button").await;
    assert_eq!((via, x, pictures), ("text", 30, 0));
    assert!(ms < 200, "{ms}");
    // Written twice: the name decides, before any picture could.
    let eyes = Slow { written: 2, ..eyes };
    assert_eq!(find(&eyes, "the Save button").await.0, "uia");
}

#[tokio::test(start_paused = true)]
async fn what_is_beside_it_or_not_certain_takes_a_picture_or_nothing() {
    for (eyes, target) in [
        (save(40), "the box next to Save"),
        (
            Slow {
                written: 2,
                ..Slow::default()
            },
            "the Save button",
        ),
    ] {
        assert_eq!(find(&eyes, target).await.3, 1, "{target}");
        let sure = locate_surely(&eyes, target, Some("Save"), false).await;
        assert!(sure.is_err(), "{target}");
    }
}

/// The text reader may miss one of two: then what it read once is no proof.
#[tokio::test(start_paused = true)]
async fn two_of_one_name_are_not_settled_by_reading_one_of_them() {
    let eyes = Slow {
        several: true,
        written: 1,
        ..save(40)
    };
    assert!(locate_surely(&eyes, "Save", None, false).await.is_err());
    let second = "the second Save button";
    let eyes = Slow {
        written: 1,
        ..save(40)
    };
    assert!(
        locate_surely(&eyes, second, Some("Save"), false)
            .await
            .is_err()
    );
}

/// A window that hangs must not hold up the model for long.
#[tokio::test(start_paused = true)]
async fn the_search_for_a_few_words_gives_up_soon() {
    let began = Instant::now();
    let found = locate_surely(&save(5000), "Save", None, false).await;
    assert!(found.is_err());
    assert!(began.elapsed() <= Duration::from_secs(1));
}

/// "Where is Paris" may be no question about the screen at all.
#[tokio::test(start_paused = true)]
async fn a_short_look_is_short() {
    let began = Instant::now();
    assert!(locate_surely(&save(900), "Save", None, true).await.is_err());
    assert!(began.elapsed() <= HEAD_START);
    assert!(locate_surely(&save(40), "Save", None, true).await.is_ok());
}
