//! What this computer finds on the screen by itself, and only what can be no
//! other thing: by the name Windows gives it, or by where it is written.

use super::point_answer::Located;
use super::point_at::Eyes;
use crate::domain::named::{Kind, Sight, asks_for_another, names_in, same};
use crate::domain::reading::only_place;
use std::time::Duration;

/// How long the names alone are searched before the text is read as well.
pub(super) const HEAD_START: Duration = Duration::from_millis(150);
/// And how long all of it may take before the model gets the words: a page with
/// 3,000 links answers in 0.6 s, a window that hangs never does.
const GIVES_UP: Duration = Duration::from_secs(1);

/// The thing `target` names in the window in front, when it can be no other:
/// no picture is taken, and no model asked.
async fn certain(eyes: &dyn Eyes, target: &str, name: Option<&str>) -> Sight<Located> {
    // Longer than this it is a description, and no name to look up.
    const LONGEST: usize = 8;
    let called = name.unwrap_or(target);
    if asks_for_another(target, called) {
        return Sight::Unclear;
    }
    if called.split_whitespace().count() > LONGEST {
        return Sight::Nothing;
    }
    match eyes.the_one(called).await {
        // Written words of a letter or two are everywhere on a screen.
        Sight::One(it) if it.kind == Kind::Other && same(&it.name).chars().count() < 3 => {
            Sight::Unclear
        }
        Sight::One(it) => Sight::One(Located::named(&it)),
        Sight::Unclear => Sight::Unclear,
        Sight::Nothing => Sight::Nothing,
    }
}

/// The same, or else the only place in that window where it is written: some
/// programs name nothing, and a long page takes half a second to search.
pub(super) async fn surely(eyes: &dyn Eyes, target: &str, name: Option<&str>) -> Option<Located> {
    let named = certain(eyes, target, name);
    let written = async {
        tokio::time::sleep(HEAD_START).await;
        written_once(eyes, target, name).await
    };
    tokio::pin!(named, written);
    tokio::select! {
        biased;
        hit = &mut named => match hit {
            Sight::One(hit) => Some(hit),
            // The text reader may have missed one of two.
            Sight::Unclear => None,
            Sight::Nothing => written_once(eyes, target, name).await,
        },
        place = &mut written => match place {
            None => named.await.one(),
            place => place,
        },
    }
}

async fn written_once(eyes: &dyn Eyes, target: &str, name: Option<&str>) -> Option<Located> {
    let words = eyes.front_words().await;
    let names = names_in(name.unwrap_or(target));
    let place = names
        .iter()
        .find_map(|n| only_place(&words, n, target))
        .filter(|place| place.front && place.apart)?;
    Some(Located::written(&place, Some(target)))
}

/// Where the thing the user named is, by what this computer finds itself. What
/// isn't there once, plain to see, is an error: nothing is guessed.
/// `short`: only a glance at the names, for words that are more likely about
/// something else ("where is Paris").
pub async fn locate_surely(
    eyes: &dyn Eyes,
    target: &str,
    name: Option<&str>,
    short: bool,
) -> Result<Located, String> {
    let search = async {
        match short {
            true => certain(eyes, target, name).await.one(),
            false => surely(eyes, target, name).await,
        }
    };
    let limit = if short { HEAD_START } else { GIVES_UP };
    let found = tokio::time::timeout(limit, search).await.ok().flatten();
    found.ok_or_else(|| format!("nothing in front is certain to be {target:?}"))
}
