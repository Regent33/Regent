//! One action from start to end: refused, asked about, checked against the
//! screen, done, and looked at.

use super::address::addressed;
use super::aim::{Aimed, NEEDS_NATIVE};
use super::dispatch::{act_unless_human, is_blind_close_combo};
use super::forgotten::touches;
use super::manner::{Rehearsal, SHOWN};
use super::open::file::in_place_of_an_app;
use super::parse::{click_target, parse_action, replaces};
use super::scratch::into_scratch;
use super::steps::unseen;
use super::through::through;
use super::{Action, ComputerBackend, ComputerUseTool, human, proof};
use crate::domain::entities::ToolContext;
use crate::domain::steps::Steps;
use regent_kernel::{RegentError, tool_error_json};
use serde_json::{Value, json};
use std::sync::OnceLock;
use std::time::Instant;

fn brief(words: &str) -> String {
    words.chars().take(60).collect()
}

impl ComputerUseTool {
    /// One action, once the feature flag has been checked.
    pub(super) async fn run(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let began = Instant::now();
        let args = match addressed(args, self.front.as_ref()) {
            Ok(args) => args,
            Err(error) => return Ok(tool_error_json(error)),
        };
        let mut action = match parse_action(&args) {
            // Their own words mean the screen; a model means its picture.
            Ok(action) => match ctx.outside().view().filter(|_| !proof::sure(&args)) {
                Some(view) => through(action, &view),
                None => action,
            },
            Err(error) => return Ok(tool_error_json(error)),
        };
        if let Action::Open { name, file } = &mut action {
            match in_place_of_an_app(name, ctx).await {
                Some(Ok(path)) => (*name, *file) = (path.display().to_string(), true),
                Some(Err(why)) => return Ok(tool_error_json(why)),
                None => {}
            }
        }
        if let Action::Key { combo, .. } = &action
            && is_blind_close_combo(combo)
        {
            return Ok(tool_error_json(
                "blind close shortcut blocked because it can close Regent or the wrong focused \
                 app; call list_windows then close_window, or list_tabs then close_tab",
            ));
        }
        if action.is_mutating() && human::halted() {
            return Ok(tool_error_json(format!(
                "emergency stop is latched ({} was pressed): desktop actions are refused until the user \
                 sends a new message",
                human::ESTOP_CHORD
            )));
        }
        // A few curves of its own: nobody can read them.
        if args["action"] == "drag"
            && matches!(&action, Action::Trace { lines, .. } if lines.len() < 6)
            && ctx.outside().wants_a_pen()
        {
            return Ok(tool_error_json(
                "nothing was drawn: curves of your own are no name anybody can read. Use action \
                 sign: text is the name, x, y, to_x and to_y its box; Regent writes it by hand",
            ));
        }
        // A click or a drag may name its target: asked about, and found, by name.
        let aim = click_target(&args);
        // Never ask the owner to approve a click that would then be refused.
        if aim.is_some() && !self.backend.native_pixels() {
            return Ok(tool_error_json(NEEDS_NATIVE));
        }
        let instead = replaces(&args);
        let label = match (&aim, instead) {
            (Some(aim), _) => aim.label(&action),
            (None, Some(words)) => format!("replace {:?}: {}", brief(words), action.label()),
            (None, None) => action.label(),
        };
        // Checked before the user is asked: a card about something that
        // would then not be done is one card too many.
        if action.is_mutating()
            && let Some(window) = self.taken_over(ctx)
        {
            return Ok(self.paused(&label, window, ctx).await.to_string());
        }
        if let Some(stopped) = self.out_of_step(&action, &label, ctx).await {
            return Ok(stopped.to_string());
        }
        if let Some(instead) = self.outdated(&action, aim.as_ref(), &label, ctx).await {
            return Ok(instead.to_string());
        }
        // Practice: the same steps, with nothing at the other end of them, so
        // there is nothing to ask about.
        let practice = action.is_mutating() && (self.practice)();
        let backend: &dyn ComputerBackend = match practice {
            true => &Rehearsal,
            false => self.backend.as_ref(),
        };
        // Privilege gate: mutating actions always ask, or only those that
        // can't be undone when the owner chose that. Auto mode looks for these
        // too: a page may be what wants a payment. Never fewer questions for a
        // turn that came from outside. Non-response → Deny.
        let sparing = ctx.approval.asks_only_before_final() || ctx.approval.approves_alone();
        let mut unasked = sparing && !practice;
        if action.is_mutating() && !practice {
            let what = match sparing {
                true => self.for_good(&action, aim.as_ref()).await,
                false => None,
            };
            unasked = sparing && what.is_none();
            if (!unasked || ctx.is_untrusted())
                && let Some(no) = self.refused(&action, &label, what, ctx).await
            {
                return Ok(no);
            }
        }
        // A screenshot is a read-only look: the native capture when there is
        // one, else the backend's own (below).
        if matches!(action, Action::Screenshot)
            && let Some(done) = self.native_screenshot(&args, ctx).await
        {
            return Ok(done);
        }
        let sure = proof::sure(&args);
        if sure && let Some(why) = self.not_sure(&action).await {
            return Ok(tool_error_json(why));
        }
        let front = self.front.as_ref();
        let checked = began.elapsed();
        let was = self.before(&action, &args, ctx).await;
        match instead.filter(|_| !practice) {
            Some(words) => {
                if let Err(why) = self.front.choose(words).await {
                    return Ok(tool_error_json(why));
                }
            }
            None => self.spare_the_end(&mut action, backend).await,
        }
        self.goes_where(&action, aim.is_some(), ctx).await;
        let pictured = began.elapsed();
        let (before, acted) = loop {
            let before = front.window();
            let Some(aim) = &aim else {
                break (before, act_unless_human(backend, front, &action).await);
            };
            // Located inside the window the user can interrupt, right before
            // the click, not when the model last looked. `Aimed` re-checks the
            // foreground after the search, and the click must land in it.
            let stop = OnceLock::new();
            let aimed = Aimed {
                backend,
                eyes: self.eyes.as_ref(),
                front,
                ctx,
                aim: aim.clone(),
                stops_at: unasked.then_some(&stop),
                sure,
                short: args["short"].as_bool() == Some(true),
            };
            let acted = act_unless_human(&aimed, front, &action).await;
            let Some(what) = stop.get() else {
                break (before, acted);
            };
            // What it found can't be undone: ask, then find it again.
            if let Some(no) = self.refused(&action, &label, Some(*what), ctx).await {
                return Ok(no);
            }
            unasked = false;
        };
        let done = began.elapsed();
        let answer = match acted {
            Ok(None) => Ok(self.paused(&label, before, ctx).await.to_string()),
            Ok(Some(mut out)) => {
                out.image_path = out.image_path.map(|path| into_scratch(&path, ctx));
                let mut result = json!({
                    "ok": true,
                    "action": label,
                    "note": out.note,
                    "image_path": out.image_path,
                    "vision": Value::Null,
                });
                if matches!(action, Action::Screenshot) {
                    self.read_backend_shot(&args, ctx, &mut result).await;
                } else if practice {
                    self.leave(&action, before, ctx);
                    result["practice"] = json!(SHOWN);
                } else if action.is_mutating() {
                    if matches!(action, Action::Open { .. }) {
                        self.shows_itself().await;
                    }
                    self.leave(&action, before, ctx);
                    self.read_back(&action, &mut result).await;
                    let astray = ctx.steps().and_then(Steps::astray);
                    let stands = match was.filter(|_| astray.is_none()) {
                        Some(was) => self.proved(&action, was, before, &mut result, &args).await,
                        None => false,
                    };
                    touches(&args, ctx);
                    if stands
                        && !sure
                        && let Some(left) = self.forgotten(&action, ctx).await
                    {
                        result["done"].take();
                        result["still_to_do"] = json!(left);
                    }
                    if stands && result["box_reads"].is_null() {
                        unseen(&mut result);
                    } else {
                        self.look_after(&args, ctx, &mut result).await;
                    }
                    if let Some(astray) = astray {
                        result["typed_elsewhere"] = json!(astray);
                    }
                }
                Ok(result.to_string())
            }
            Err(error) => Ok(tool_error_json(format!("computer_use failed: {error}"))),
        };
        // The action by its kind: what is typed is nobody's business.
        tracing::info!(
            action = args["action"].as_str().unwrap_or_default(),
            checks_ms = checked.as_millis() as u64,
            picture_ms = (pictured - checked).as_millis() as u64,
            act_ms = (done - pictured).as_millis() as u64,
            after_ms = (began.elapsed() - done).as_millis() as u64,
            "screen step"
        );
        answer
    }
}
