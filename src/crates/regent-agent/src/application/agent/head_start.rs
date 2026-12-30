//! The model asked while the person may still be talking. A call sends the
//! likely last words ahead, and the turn takes the answer already on its way
//! when it asks for exactly the same thing. Anything else about the turn is as
//! always: its tools, its history and what is said come from the turn itself,
//! so nothing is left of words that went on.

use super::Agent;
use regent_kernel::{ChatMessage, Picture};
use regent_providers::{
    ChatProvider, ChatRequest, ChatResponse, ProviderError, ThinkingSink, with_credit_notice,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::Instant;

/// Hears the words of an answer as they come; `None` = that was all of it.
pub type Heard = Arc<dyn Fn(Option<&str>) + Send + Sync>;

/// How long an answer waits for its turn.
const WAITS: Duration = Duration::from_secs(4);

enum Word {
    Thought(String, u32),
    Said(String),
    Done(Box<Result<ChatResponse, ProviderError>>),
}

/// The one request that is ahead, and what it learned that must be told.
#[derive(Default)]
pub(crate) struct Ahead {
    running: Option<HeadStart>,
    /// One was sent since the last turn: a turn wastes one at most.
    sent: bool,
    credit: Arc<Mutex<Option<String>>>,
}

pub(super) struct HeadStart {
    request: ChatRequest,
    provider: Arc<dyn ChatProvider>,
    words: mpsc::UnboundedReceiver<Word>,
    asked: Instant,
    taken: Arc<AtomicBool>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for HeadStart {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Agent {
    /// Asks the model what the turn for `user_text` would ask, if it started
    /// now. `heard` gets the words as they come, to have a voice ready: they
    /// are only said once the turn says them. `false`: nothing was asked, as
    /// after the first time for one turn: each is a request to the owner's
    /// model, and the turn itself asks for words that went on.
    pub async fn head_start(&mut self, user_text: &str, heard: Heard) -> bool {
        if self.ahead.sent {
            return false;
        }
        let mut messages = self.transcript.messages().to_vec();
        messages.push(ChatMessage::user(user_text));
        let mut picture = None;
        for p in self.prefetched.iter_mut().filter(|p| p.is_fresh()) {
            // A look still going is worth more than a quick answer without it.
            let Ok(found) = p.result.so_far().await else {
                return false;
            };
            let Some((text, seen)) = found else { continue };
            if let Some(mut seen) = seen {
                seen.call.clone_from(&p.call.id);
                picture = Some(seen);
            }
            messages.push(ChatMessage::assistant(None, vec![p.call.clone()]));
            messages.push(ChatMessage::tool_result(&p.call.id, &p.call.name, text));
        }
        // On a copy: where a note goes is only settled by a turn.
        self.context_notes.copy().apply(&mut messages);
        let mut request = self.request(messages, self.catalog.definitions(), picture);

        let (tx, words) = mpsc::unbounded_channel();
        if request.on_thinking.is_some() {
            let tx = tx.clone();
            request.on_thinking = Some(ThinkingSink::new(move |thought, ms| {
                tx.send(Word::Thought(thought.to_owned(), ms)).ok();
            }));
        }
        let taken = Arc::new(AtomicBool::new(false));
        let credit = Arc::clone(&self.ahead.credit);
        let provider = Arc::clone(&self.provider);
        let (asked, wanted) = (request.clone(), Arc::clone(&taken));
        let task = tokio::spawn(async move {
            let say = |word: &str| {
                heard(Some(word));
                tx.send(Word::Said(word.to_owned())).ok();
            };
            let answer = with_credit_notice(
                move |note| *credit.lock().unwrap() = Some(note),
                provider.complete_streaming(&asked, &say),
            );
            let nobody_came = async {
                // Later than `take` allows, so the two never cross.
                tokio::time::sleep(WAITS + Duration::from_secs(1)).await;
                if wanted.load(Ordering::Acquire) {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                answer = answer => {
                    if answer.is_ok() {
                        heard(None);
                    }
                    tx.send(Word::Done(Box::new(answer))).ok();
                }
                () = nobody_came => {}
            }
        });
        self.ahead.sent = true;
        self.ahead.running = Some(HeadStart {
            request,
            provider: Arc::clone(&self.provider),
            words,
            asked: Instant::now(),
            taken,
            task,
        });
        true
    }

    /// The answer already on its way to exactly `request`.
    pub(super) fn take_head_start(&mut self, request: &ChatRequest) -> Option<HeadStart> {
        self.ahead.sent = false;
        if let Some(note) = self.ahead.credit.lock().unwrap().take() {
            regent_providers::credit_notice(note);
        }
        let head = self.ahead.running.take()?;
        let fits = head.asked.elapsed() < WAITS
            && Arc::ptr_eq(&head.provider, &self.provider)
            && same(&head.request, request);
        if !fits {
            // It was sent, and its tokens are never reported.
            self.spent.missed_one();
            return None;
        }
        head.taken.store(true, Ordering::Release);
        Some(head)
    }
}

impl HeadStart {
    /// Says what came so far, then the rest as it comes. `None`: it failed
    /// before a word was said, so ask as if it had never been.
    pub(super) async fn replay(
        mut self,
        thinking: Option<&ThinkingSink>,
        say: &(dyn Fn(&str) + Send + Sync),
    ) -> Option<Result<ChatResponse, ProviderError>> {
        let mut spoke = false;
        while let Some(word) = self.words.recv().await {
            match word {
                Word::Thought(thought, ms) => {
                    if let Some(sink) = thinking {
                        sink.pass_on(&thought, ms);
                    }
                }
                Word::Said(word) => {
                    spoke = true;
                    say(&word);
                }
                Word::Done(answer) if answer.is_err() && !spoke => return None,
                Word::Done(answer) => return Some(*answer),
            }
        }
        None
    }
}

/// Whether both ask for exactly the same. Written out field by field, so one
/// added later doesn't compile before somebody says whether it counts.
fn same(a: &ChatRequest, b: &ChatRequest) -> bool {
    let ChatRequest {
        system,
        messages,
        tools,
        temperature,
        max_tokens,
        effort,
        fast,
        thinking_budget,
        cache,
        picture,
        chat,
        // Who hears the thoughts and the steps. It isn't sent.
        on_thinking: _,
        on_call: _,
    } = a;
    let shown = |picture: &Option<Picture>| {
        let picture = picture.as_ref();
        picture.map(|p| (p.mime, p.call.clone(), p.words.clone(), p.base64.clone()))
    };
    *system == b.system
        && *messages == b.messages
        && *tools == b.tools
        && *temperature == b.temperature
        && *max_tokens == b.max_tokens
        && *effort == b.effort
        && *fast == b.fast
        && *thinking_budget == b.thinking_budget
        && *cache == b.cache
        && shown(picture) == shown(&b.picture)
        && *chat == b.chat
}
