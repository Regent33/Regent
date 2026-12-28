use super::*;
use std::sync::Mutex;

/// Goes where it is told, unless it is stuck.
struct Fake {
    at: Mutex<Level>,
    stuck: bool,
}

fn device(percent: u8, stuck: bool) -> Fake {
    let muted = false;
    Fake {
        at: Mutex::new(Level { percent, muted }),
        stuck,
    }
}

#[async_trait]
impl Device for Fake {
    async fn turn(&self, change: Change) -> Result<(Level, Level), String> {
        let mut at = self.at.lock().unwrap();
        let was = *at;
        if !self.stuck {
            *at = change.of(was);
        }
        Ok((was, *at))
    }
}

struct Silent;
#[async_trait]
impl Device for Silent {
    async fn turn(&self, _: Change) -> Result<(Level, Level), String> {
        Err("no answer".into())
    }
}

#[tokio::test]
async fn the_volume_that_is_told_is_the_one_the_computer_has() {
    let speakers = device(55, false);
    let said = one(&speakers, Change::To(40)).await;
    assert_eq!(said.as_deref(), Ok("Volume 40 %, it was 55 %."));
    assert_eq!(
        one(&speakers, Change::Mute(true)).await.as_deref(),
        Ok("Muted. The volume stays at 40 %.")
    );
    let why = one(&device(55, true), Change::To(40)).await.unwrap_err();
    assert!(why.contains("did not change") && why.contains("55 %"));
}

#[tokio::test]
async fn a_screen_that_can_not_is_said_to_be_one() {
    let screens: Vec<Box<dyn Device>> = vec![Box::new(device(80, false)), Box::new(Silent)];
    let said = all(&screens, Change::By(-20)).await.unwrap();
    assert_eq!(
        said,
        "Brightness 60 %, it was 80 %. 1 of 2 screens can't be changed from the computer."
    );
    let none = all(&[Box::new(Silent)], Change::To(60)).await.unwrap_err();
    assert!(none.contains("buttons on the screen"), "{none}");
    assert!(all(&[], Change::To(60)).await.is_err());
}
