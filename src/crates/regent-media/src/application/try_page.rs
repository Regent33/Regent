//! A project's page, used in a browser of Regent's own that nobody sees: opened,
//! clicked, typed in, looked at. Two blind judges found a page's worst faults in
//! a minute of using it, and Regent had called it done without opening it
//! (2027-01-02).

mod place;
mod window;

use crate::domain::error::MediaError;
use crate::domain::keys::press;
use crate::infra::browser::Browser;
use crate::infra::frames;
pub use place::Place;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use window::Window;

/// One thing a person would do.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Click(String),
    Type(String),
    Press(String),
    Run(String),
    Wait(u64),
    Look(String),
    Size([u32; 2]),
    Dark(bool),
    Window(usize),
    Reload(bool),
}

#[derive(Debug, Default)]
pub struct Tried {
    /// What came of each step.
    pub steps: Vec<Value>,
    /// What the page complained about when it opened.
    pub opened: Vec<String>,
    pub text: String,
    /// All looks on one picture, a JPEG.
    pub picture: Vec<u8>,
}

const SIZE: (u32, u32) = (1280, 800);
/// A page that doesn't answer for so long is stuck.
const PATIENCE: Duration = Duration::from_secs(30);
const LONGEST_WAIT: u64 = 10_000;
const WINDOWS: usize = 3;
const LOOKS: usize = 9;
const TYPED: usize = 2_000;

struct Try {
    windows: Vec<Window>,
    at: usize,
    looks: Vec<(String, Vec<u8>)>,
    place: Place,
    size: (u32, u32),
    dark: bool,
    browser: Browser,
}

/// Opens the page and does `steps`. A step that fails says so and the next one
/// is done all the same; a page that stays stuck ends it.
pub async fn try_page(place: Place, steps: Vec<Step>) -> Result<Tried, MediaError> {
    let browser = match &place {
        Place::Server { port, .. } => Browser::launch_beside(*port, SIZE).await?,
        Place::File { .. } => Browser::launch(SIZE.0, SIZE.1).await?,
    };
    let mut all = Try {
        windows: Vec::new(),
        at: 0,
        looks: Vec::new(),
        place,
        size: SIZE,
        dark: false,
        browser,
    };
    all.open().await?;
    let mut tried = Tried {
        opened: all.window().complaints().await,
        ..Tried::default()
    };
    let looks_last = matches!(steps.last(), Some(Step::Look(_)));
    for step in steps
        .into_iter()
        .chain((!looks_last).then(|| Step::Look("at the end".into())))
    {
        let (said, began) = (describe(&step), Instant::now());
        let done = tokio::time::timeout(PATIENCE, all.step(step)).await;
        let mut came = match done {
            Ok(Ok(Value::Null)) => json!({ "step": said }),
            Ok(Ok(value)) => json!({ "step": said, "gave": value }),
            Ok(Err(why)) => json!({ "step": said, "failed": why.to_string() }),
            Err(_) => {
                let stuck = format!("the page doesn't answer any more, after {PATIENCE:?}");
                tried.steps.push(json!({ "step": said, "failed": stuck }));
                break;
            }
        };
        came["ms"] = json!(began.elapsed().as_millis() as u64);
        let errors = all.window().complaints().await;
        if !errors.is_empty() {
            came["errors"] = json!(errors);
        }
        tried.steps.push(came);
    }
    let text = all.window().eval("__regentTry.text()");
    if let Ok(Ok(text)) = tokio::time::timeout(PATIENCE, text).await {
        tried.text = text.as_str().unwrap_or_default().to_owned();
    }
    tried.picture = window::sheet(&all.browser, &all.looks).await?;
    Ok(tried)
}

fn describe(step: &Step) -> String {
    let short = |text: &str| text.chars().take(80).collect::<String>();
    match step {
        Step::Click(what) => format!("click {}", short(what)),
        Step::Type(what) => format!("type {}", short(what)),
        Step::Press(what) => format!("press {}", short(what)),
        Step::Run(what) => format!("run {}", short(what)),
        Step::Wait(ms) => format!("wait {ms}"),
        Step::Look(what) => format!("look: {}", short(what)),
        Step::Size([width, height]) => format!("size {width} x {height}"),
        Step::Dark(on) => format!("dark {on}"),
        Step::Window(number) => format!("window {number}"),
        Step::Reload(_) => "reload".to_owned(),
    }
}

impl Try {
    fn window(&self) -> &Window {
        &self.windows[self.at]
    }

    async fn open(&mut self) -> Result<(), MediaError> {
        let place = self.place.clone();
        let may = move |url: &str| place.may_load(url);
        let window = Window::open(&self.browser, self.place.url(), may).await?;
        window.dress(self.size, self.dark).await?;
        self.windows.push(window);
        self.at = self.windows.len() - 1;
        Ok(())
    }

    async fn step(&mut self, step: Step) -> Result<Value, MediaError> {
        match step {
            Step::Click(what) => return self.window().click(&what).await,
            Step::Type(text) => {
                for letter in text.chars().take(TYPED) {
                    let key = match letter {
                        '\n' => press("Enter"),
                        '\t' => press("Tab"),
                        letter => press(&letter.to_string()),
                    };
                    self.window().keys(key.into_iter().flatten()).await?;
                }
            }
            Step::Press(key) => {
                let keys =
                    press(&key).ok_or_else(|| MediaError::Invalid(format!("no key `{key}`")))?;
                self.window().keys(keys).await?;
            }
            Step::Run(code) => {
                let gave = self.window().eval(&code).await?.to_string();
                let short: String = gave.chars().take(2_000).collect();
                return Ok(serde_json::from_str(&short).unwrap_or(Value::String(short)));
            }
            Step::Wait(ms) => tokio::time::sleep(Duration::from_millis(ms.min(LONGEST_WAIT))).await,
            Step::Look(name) if self.looks.len() < LOOKS => {
                let (width, height) = self.size;
                let png = frames::capture_png(&self.window().page, width, height).await?;
                self.looks.push((name, png));
                return Ok(Value::Null);
            }
            Step::Look(_) => return Err(MediaError::Invalid(format!("{LOOKS} looks at most"))),
            Step::Size([width, height]) => {
                self.size = (width.clamp(240, 2560), height.clamp(240, 2000));
                for window in &self.windows {
                    window.dress(self.size, self.dark).await?;
                }
            }
            Step::Dark(on) => {
                self.dark = on;
                for window in &self.windows {
                    window.dress(self.size, self.dark).await?;
                }
            }
            Step::Window(number) if (1..=self.windows.len()).contains(&number) => {
                self.at = number - 1;
                self.window()
                    .page
                    .call("Page.bringToFront", json!({}))
                    .await?;
            }
            Step::Window(number) if number == self.windows.len() + 1 && number <= WINDOWS => {
                self.open().await?;
            }
            Step::Window(_) => {
                return Err(MediaError::Invalid(format!(
                    "windows are 1 to {WINDOWS}, one after the other"
                )));
            }
            Step::Reload(_) => self.window().reload().await?,
        }
        self.window()
            .eval("__regentTry.drawn()")
            .await
            .map(|_| Value::Null)
    }
}

#[cfg(test)]
#[path = "tests/try_page.rs"]
mod tests;
