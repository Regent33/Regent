//! A read-only tool call code makes ahead of a turn (Gatekeeper plan §4.2).
//! Regent anywhere reads the screen while the key is still held. The call
//! and its result join the transcript right after the next user message, as
//! if the model had made the call: the first model call already has the data,
//! and the output keeps its tool-result framing (data, never instructions).

use super::Agent;
use regent_kernel::{ChatMessage, Picture, RegentError, ToolCall};
use serde_json::Value;
use std::time::{Duration, Instant};

/// Show the call's own model the screen, when it is known to see, instead of
/// having a picture model describe it first: one model fewer to wait for.
/// `false` = every look is read by the picture model, as before 2026-12-23.
const SHOW_THE_SCREEN: bool = true;
/// Older than this, it belongs to a question that never came.
const FRESH: Duration = Duration::from_secs(60);
/// The file coding agents read first for a project's own rules.
const PROJECT_NOTES: &str = "AGENTS.md";
/// One of these, and the folder is a project. Any other folder may hold private
/// things, and nobody asked about its files yet, but for a coding task: that is
/// about the files here.
const PROJECT: [&str; 7] = [
    ".git",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "requirements.txt",
    "go.mod",
    "pom.xml",
];
/// More files than this, and the list says less than it costs. The look ends
/// there, so a big project is no slower than a small one.
const GLANCE: usize = 80;
/// Nobody waits longer for it.
const GLANCE_WAIT: Duration = Duration::from_millis(150);

pub(crate) struct Prefetched {
    pub(super) call: ToolCall,
    pub(super) result: Read,
    at: Instant,
}

impl Prefetched {
    pub(super) fn is_fresh(&self) -> bool {
        self.at.elapsed() < FRESH
    }
}

// A hold begins the look before the question arrives. Allow a little
// time for a nearly finished look, never an entire remote vision timeout.
const SCREEN_GRACE: Duration = Duration::from_millis(350);

// Only an existing authorized look can wait longer. Never use the popup's
// appended screen instructions to decide what the caller actually asked.
fn screen_wait(text: &str) -> Duration {
    let words = text
        .split("\n\n[Regent anywhere:")
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let screen = words.split(|c: char| !c.is_alphanumeric()).any(|w| {
        matches!(
            w,
            "screen" | "screenshot" | "monitor" | "desktop" | "pointer" | "cursor" | "onscreen"
        )
    });
    if screen
        || [
            "what is this",
            "what's this",
            "what do you see",
            "what can you see",
            "look at this",
            "read this",
            "explain this",
            "where do i click",
            "what am i looking at",
            "can you see this",
            "what does this say",
        ]
        .iter()
        .any(|phrase| words.contains(phrase))
    {
        Duration::from_secs(8)
    } else {
        SCREEN_GRACE
    }
}

pub(super) enum Read {
    Ready(String),
    Screen(ScreenRead),
    /// A look that is over, and what came of it.
    Looked(Option<Look>),
    /// Not a read: something done for them already (see `ahead`).
    Done(String),
}

/// What the look found, and the picture itself when the model gets it.
pub(super) type Look = (String, Option<Picture>);

impl Read {
    /// What there is to give the model by now. `Err`: still looking.
    pub(super) async fn so_far(&mut self) -> Result<Option<Look>, ()> {
        if let Self::Screen(look) = self {
            if !look.0.is_finished() {
                return Err(());
            }
            *self = Self::Looked((&mut look.0).await.ok().flatten());
        }
        Ok(match self {
            Self::Ready(text) | Self::Done(text) => Some((text.clone(), None)),
            Self::Looked(look) => look.clone(),
            Self::Screen(_) => None,
        })
    }
}

pub(super) struct ScreenRead(tokio::task::JoinHandle<Option<Look>>);

impl Drop for ScreenRead {
    fn drop(&mut self) {
        // Also covers a superseded hold, rewind, expiry or closed session.
        self.0.abort();
    }
}

/// The text on the picture leaves the result: it is only for a model that
/// can't see, and would otherwise stay in the conversation for good. A result
/// without any (sharing stopped, too slow) is not about this picture.
pub(super) fn apart(text: String, picture: Option<Picture>) -> Look {
    let parts = picture.and_then(|mut picture| {
        let mut result: Value = serde_json::from_str(&text).ok()?;
        let words = result.as_object_mut()?.remove("text_on_screen")?;
        picture.words = words.as_str()?.to_owned();
        Some((result.to_string(), Some(picture)))
    });
    parts.unwrap_or((text, None))
}

/// `call` with the wish for the picture itself, for a model that can see. A
/// picture model that describes it first took 3 to 5 seconds at every look
/// (2026-12-27). Only what runs is changed, never what is kept of the call.
pub(super) fn to_be_shown(call: &ToolCall) -> ToolCall {
    let mut call = call.clone();
    if SHOW_THE_SCREEN
        && call.name == "computer_use"
        && let Ok(Value::Object(mut args)) = serde_json::from_str(&call.arguments)
    {
        args.insert("attach".into(), true.into());
        call.arguments = Value::Object(args).to_string();
    }
    call
}

impl Agent {
    /// Runs `name(args)` now if it is on the read-only allowlist and keeps the
    /// result for the next turn. `false`: refused, nothing ran.
    pub async fn prefetch(&mut self, name: &str, args: Value) -> bool {
        let Some(result) = self.read(name, &args).await else {
            return false;
        };
        self.prefetched.clear();
        self.keep(name, args.to_string(), result);
        true
    }

    pub(super) async fn read(&self, name: &str, args: &Value) -> Option<Read> {
        let catalog = std::sync::Arc::clone(&self.catalog);
        let result = if name == "computer_use" && args["action"] == "screenshot" {
            let context = self.tool_context.clone();
            let mut request = args.clone();
            if SHOW_THE_SCREEN && self.provider.sees_pictures() {
                request["attach"] = true.into();
            }
            Read::Screen(ScreenRead(tokio::spawn(async move {
                // One left by a look that was cut short is not this one's.
                drop(context.outside().take_picture());
                let text = catalog
                    .run_read_only("computer_use", &request, &context)
                    .await?;
                Some(apart(text, context.outside().take_picture()))
            })))
        } else {
            let result = catalog.run_read_only(name, args, &self.tool_context);
            Read::Ready(result.await?)
        };
        Some(result)
    }

    pub(super) fn keep(&mut self, name: &str, arguments: String, result: Read) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        self.prefetched.push(Prefetched {
            call: ToolCall {
                id: format!("{}{stamp}_{}", Picture::AHEAD, self.prefetched.len()),
                name: name.to_owned(),
                arguments,
            },
            result,
            at: Instant::now(),
        });
    }

    /// A new session in a project: its first message carries the folder's
    /// `AGENTS.md` and the list of its files, as calls the model could have made.
    /// Most of its work began with that look, a whole step (2026-12-28). Not on a
    /// resumed session, and never over a read that is already waiting.
    pub async fn look_at_the_project(&mut self) -> bool {
        if !self.transcript.is_empty() || !self.prefetched.is_empty() {
            return false;
        }
        let here = self.tool_context.cwd.clone();
        let notes = here.join(PROJECT_NOTES).is_file();
        let coding = self.config.source == "code";
        if !notes && !coding && !PROJECT.iter().any(|name| here.join(name).exists()) {
            return false;
        }
        if notes {
            // With a range comes all that one read holds, not only the beginning.
            let args = serde_json::json!({ "path": PROJECT_NOTES, "offset": 1 });
            self.prefetch("read_file", args).await;
        }
        let all = serde_json::json!({ "pattern": "**/*", "max_results": GLANCE });
        // On the side: a list with a stranger's file in it is dropped, and then
        // it counts for nothing. Else every chat in such a folder began as one
        // that had read a page.
        let aside = self.tool_context.for_job();
        let look = self.catalog.run_read_only("glob", &all, &aside);
        if let Ok(Some(files)) = tokio::time::timeout(GLANCE_WAIT, look).await
            && files.starts_with(r#"{"files":[""#)
            && files.ends_with(r#""truncated":false}"#)
            && aside.outside().source().is_none()
        {
            self.keep("glob", all.to_string(), Read::Ready(files));
        }
        !self.prefetched.is_empty()
    }

    /// Right after the turn's user message: what is still fresh, in order.
    pub(super) async fn attach_prefetched(&mut self, user_text: &str) -> Result<(), RegentError> {
        self.context_notes.show(None);
        for p in std::mem::take(&mut self.prefetched) {
            if p.is_fresh() {
                self.attach(p, user_text).await?;
            }
        }
        Ok(())
    }

    async fn attach(&mut self, p: Prefetched, user_text: &str) -> Result<(), RegentError> {
        let found = match p.result {
            Read::Ready(text) | Read::Done(text) => Some((text, None)),
            Read::Looked(look) => look,
            Read::Screen(mut read) => tokio::select! {
                biased;
                ()=self.cancel.cancelled()=>return Err(RegentError::Interrupted),
                result=tokio::time::timeout(screen_wait(user_text), &mut read.0)=>
                    result.ok().and_then(Result::ok).flatten(),
            },
        };
        let Some((text, picture)) = found else {
            tracing::debug!("screen look unavailable at turn start");
            return Ok(());
        };
        if let Some(mut picture) = picture {
            picture.call.clone_from(&p.call.id);
            self.context_notes.show(Some(picture));
        }
        let result = ChatMessage::tool_result(&p.call.id, &p.call.name, text);
        for message in [ChatMessage::assistant(None, vec![p.call]), result] {
            self.transcript.push(message.clone())?;
            self.persist(message, None, None).await?;
        }
        Ok(())
    }
}
