//! Opening an app by its name in the computer's own list of apps. A name it
//! doesn't have is refused, so words can never become a program to run.

#[path = "open_file.rs"]
pub(super) mod file;

use super::{native, open_os as os, windows};
use crate::domain::apps::{App, named};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The list is kept, and read again behind the next use after this long: an
/// app installed since is then known.
const KEPT: Duration = Duration::from_secs(600);
/// How long a window is waited for, and how often it is looked for.
const APPEARS: Duration = Duration::from_secs(4);
/// And one more of the app that is in front: many have only one.
const ANOTHER: Duration = Duration::from_millis(1200);
const EVERY: Duration = Duration::from_millis(40);
/// In the note of an app that started and shows nothing yet.
pub(super) const NOT_YET: &str = "no new window yet";

#[derive(Default)]
struct List {
    apps: Arc<[App]>,
    read_at: Option<Instant>,
    reading: bool,
}
static LIST: Mutex<Option<List>> = Mutex::new(None);

fn list<T>(with: impl FnOnce(&mut List) -> T) -> T {
    let mut list = LIST.lock().unwrap_or_else(PoisonError::into_inner);
    with(list.get_or_insert_default())
}

/// The apps known now, without waiting; none before the first reading.
pub(super) fn known() -> Arc<[App]> {
    // Off Windows there is no list; a test never reads this computer's.
    if !cfg!(windows) || cfg!(test) {
        return Arc::default();
    }
    let (apps, stale) = list(|l| {
        let stale = !l.reading && l.read_at.is_none_or(|at| at.elapsed() > KEPT);
        l.reading |= stale;
        (Arc::clone(&l.apps), stale)
    });
    if stale && let Ok(runtime) = tokio::runtime::Handle::try_current() {
        runtime.spawn(read());
    }
    apps
}

/// Reads the list from Windows and keeps it.
async fn read() -> Arc<[App]> {
    let rows = tokio::task::spawn_blocking(|| os::installed().map_err(|e| e.to_string()));
    let rows = match rows.await {
        Ok(Ok(rows)) => rows,
        Ok(Err(error)) => {
            tracing::warn!(%error, "the installed apps could not be listed");
            Vec::new()
        }
        Err(_) => Vec::new(),
    };
    let apps: Arc<[App]> = rows
        .iter()
        .filter_map(|(name, id)| App::listed(name, id))
        .chain(App::settings().filter(|_| !rows.is_empty()))
        .collect();
    list(|l| {
        l.reading = false;
        l.read_at = Some(Instant::now());
        // A failed reading doesn't forget the apps that were there.
        if !apps.is_empty() {
            l.apps = Arc::clone(&apps);
        }
        Arc::clone(&l.apps)
    })
}

/// What a window that shows the file at `path` has in its title.
fn title(path: &str) -> String {
    let name = std::path::Path::new(path).file_stem().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// The app called `name`, or what to tell the model instead.
fn pick(name: &str, apps: &[App]) -> Result<App, String> {
    if let Some(app) = named(name, apps) {
        return Ok(app.clone());
    }
    let name = name.trim().to_lowercase();
    let like: Vec<&str> = apps
        .iter()
        .map(|app| app.name.as_str())
        .filter(|app| !name.is_empty() && app.to_lowercase().contains(&name))
        .take(5)
        .collect();
    Err(match like.is_empty() {
        true => format!("no installed app is called {name:?}"),
        false => format!("which one? installed: {}", like.join(", ")),
    })
}

/// Opens the app called `name`, or the `file` that lies there, and waits for its window. The window, when one
/// came, and what to tell the model.
pub(super) async fn open(name: &str, file: bool) -> Result<(Option<i64>, String), String> {
    let (id, name): (String, String) = match file {
        true => (name.to_owned(), title(name)),
        false => {
            let apps = known();
            let apps = match named(name, &apps) {
                Some(_) => apps,
                None => read().await,
            };
            let app = pick(name, &apps)?;
            (app.id, app.name)
        }
    };
    let (there, front) = (os::windows(), native::front());
    let here = windows::is_in_front(&name);
    // The shell may wait on the app it starts: never on the runtime.
    tokio::task::spawn_blocking(move || match file {
        true => os::start(&id),
        false => os::launch(&id),
    })
    .await
    .map_err(|e| e.to_string())??;
    let began = Instant::now();
    while began.elapsed() < if here { ANOTHER } else { APPEARS } {
        tokio::time::sleep(EVERY).await;
        let now = native::front();
        // A notification that has the keyboard isn't the app.
        if now != front && now != 0 && !native::is_panel(now) {
            return Ok((Some(now as i64), format!("opened {name}")));
        }
        // Windows may leave a new window behind the one the user is in.
        let new = os::windows().into_iter().find(|w| !there.contains(w));
        // One that was open already may stay behind as well.
        let old = || windows::wanted(Some(&name), windows::For::Front).ok();
        let old = || old().filter(|_| began.elapsed() > ANOTHER);
        let window = new.map(|w| w as i64).or_else(|| old().map(|w| w.id as i64));
        if let Some(window) = window
            && native::focus(window).await.is_ok()
        {
            return Ok((Some(window), format!("opened {name}")));
        }
    }
    Ok(match here {
        true => (Some(front as i64), format!("{name} is in front")),
        false => (None, format!("started {name}; {NOT_YET}")),
    })
}

#[cfg(test)]
#[path = "tests/open.rs"]
mod tests;
