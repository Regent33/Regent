use std::collections::HashMap;
use std::process::{Child, Command};
use std::time::Duration;

/// The practice window, closed when the test ends, however it ends.
pub struct Practice {
    pub dir: tempfile::TempDir,
    child: Child,
    pub places: HashMap<String, [i32; 4]>,
}

impl Practice {
    pub async fn open() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let script = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/practice_window.ps1"
        );
        let child = Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                script,
                "-Folder",
            ])
            .arg(dir.path())
            .spawn()
            .unwrap();
        let mut practice = Self {
            dir,
            child,
            places: HashMap::new(),
        };
        for _ in 0..200 {
            if let Ok(places) = std::fs::read(practice.dir.path().join("places.json")) {
                practice.places = serde_json::from_slice(&places).unwrap();
                tokio::time::sleep(Duration::from_millis(500)).await;
                return practice;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("the practice window never opened");
    }

    pub fn middle(&self, name: &str) -> (i32, i32) {
        let [x, y, w, h] = self.places[name];
        (x + w / 2, y + h / 2)
    }

    /// Waits for a line that starts with `start` and wasn't there before.
    pub async fn heard(&self, start: &str, after: usize) -> String {
        for _ in 0..150 {
            if let Some(line) = self
                .log()
                .into_iter()
                .skip(after)
                .find(|l| l.starts_with(start))
            {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the window never saw {start:?}; it saw {:?}", self.log());
    }

    pub fn log(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.dir.path().join("log.txt")).unwrap_or_default();
        text.lines().map(str::to_owned).collect()
    }
}

impl Drop for Practice {
    fn drop(&mut self) {
        let _ = std::fs::write(self.dir.path().join("quit"), "");
        for _ in 0..30 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.child.kill();
    }
}
