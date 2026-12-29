//! The model's answer, read as data and nothing else.

use super::names::{safe_name, same, visible};
use serde::Deserialize;
use serde::de::DeserializeOwned;

/// What one source says about one topic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Safe as a file name.
    pub title: String,
    /// The model's words: [`super::plain`] makes them safe to write.
    pub claims: Vec<String>,
    /// Titles it named; those that are no page are dropped when written.
    pub links: Vec<String>,
}

/// A field that isn't here ("memory", "delete", a source to sign with) makes
/// the whole answer invalid.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    pages: Vec<Page>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    title: String,
    claims: Vec<String>,
    #[serde(default)]
    links: Vec<String>,
}

/// The JSON in a model's `answer`, without what it said around it. The error
/// says where it breaks and repeats none of the model's words.
pub(crate) fn json<T: DeserializeOwned>(answer: &str) -> Result<T, String> {
    let json = answer
        .find('{')
        .zip(answer.rfind('}'))
        .and_then(|(from, to)| answer.get(from..=to))
        .ok_or("the model's answer holds no list")?;
    serde_json::from_str(json).map_err(|e| {
        let (line, column) = (e.line(), e.column());
        format!("the model's answer is broken or cut off at line {line}, column {column}")
    })
}

/// The pages in the model's `answer`. Broken or cut off is an error: half an
/// answer never becomes half a page.
pub fn parse_answer(answer: &str) -> Result<Vec<Draft>, String> {
    let answer: Answer = json(answer)?;
    let mut drafts: Vec<Draft> = Vec::new();
    for page in answer.pages {
        let title = safe_name(&page.title)
            .ok_or_else(|| format!("the model named a page {:?}", page.title))?;
        let mut claims = page.claims;
        claims.retain(|claim| !visible(claim).trim().is_empty());
        if claims.is_empty() {
            continue;
        }
        // One page a topic, even when the model wrote it twice.
        match drafts.iter_mut().find(|d| same(&d.title, &title)) {
            Some(draft) => {
                draft.claims.extend(claims);
                draft.links.extend(page.links);
            }
            None => drafts.push(Draft {
                title,
                claims,
                links: page.links,
            }),
        }
    }
    if drafts.is_empty() {
        return Err("the model found nothing to write down in it".to_owned());
    }
    Ok(drafts)
}
