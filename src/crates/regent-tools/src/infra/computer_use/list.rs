//! Several steps in one call: `then`. Models send one tool call per answer, so
//! "click, select all, type, enter" cost four answers of 2.3 s each (the
//! owner's calls, 2026-12-26: 13 to 36 answers a task, one action in each).
//! Every step goes through the tool as if it had come alone, with all its
//! checks and questions, and the first that doesn't work out ends the list.

use super::{ComputerUseTool, keys};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::domain::steps::Steps;
use async_trait::async_trait;
use regent_kernel::{RegentError, tool_error_json};
use serde_json::{Value, json};

const MOST: usize = 60;
/// Presses of one key in one step.
const MOST_PRESSES: u64 = 50;
/// What the call says about the whole list belongs to its last step.
pub(super) const OF_THE_WHOLE: [&str; 4] = ["say", "look", "question", "attach"];
/// Two drags in one call draw something. That it is there is only known once it
/// is looked at: "I redrew the house with a roof" was said of one without.
const DRAWS: usize = 2;
const DRAWN: &str = "Something was just drawn here. Name every part of it that you see, one by \
                     one, and where it is. Say what runs over the edge of the sheet, is cut off, \
                     doesn't meet or looks wrong.";
/// A step that was taken out of its list, and isn't one again: the look after a
/// drawing was made twice, once by a second model for 4.5 s (2026-12-28).
pub(super) const ONE: &str = "one";
pub(in crate::infra) const LOOK_FIRST: &str = "Not said to the user yet. Compare this with what they asked for: do \
                          what is missing or wrong once more (drawn parts inside the area can_press \
                          gives, meeting each other and fitting in size), and only then say what \
                          is really there.";

/// A key to press more than once: `amount`. With a volume key that may be meant
/// as a percentage, so one of those is one press.
fn presses(step: &Value) -> Option<u64> {
    let combo = step["keys"].as_str().filter(|_| step["action"] == "key")?;
    let key = !keys::everywhere(combo) && step["hold_ms"].as_u64().unwrap_or(0) == 0;
    step["amount"].as_u64().filter(|n| key && *n > 1)
}

/// The steps of a call that has more than one, or why it can't be one.
pub(in crate::infra) fn steps(args: &Value) -> Option<Result<Vec<Value>, &'static str>> {
    let once = json!([]);
    let then = args.get("then").filter(|then| !then.is_null());
    let alone = presses(args).is_some() || by_curves(args) || args["drawn"] == true;
    let alone = alone && args[ONE] != true;
    let then = then.or(alone.then_some(&once))?;
    let Some(rest) = then.as_array() else {
        return Some(Err("then takes a list of steps, each like this call"));
    };
    if rest.len() >= MOST {
        return Some(Err("too many steps in one call: at most 60"));
    }
    let mut first = args.clone();
    let mut whole: Vec<(&str, Value)> = match first.as_object_mut() {
        Some(call) => {
            call.remove("then");
            let own = |name| call.remove(name).map(|value| (name, value));
            OF_THE_WHOLE.into_iter().filter_map(own).collect()
        }
        None => return Some(Err("a step is an object with an action")),
    };
    let mut all = vec![first];
    for step in rest {
        unfold(step, &mut all);
    }
    if all.len() > MOST {
        return Some(Err("too many steps in one call: at most 60"));
    }
    // The screen is waited for before each step as it is.
    all.retain(|step| step["action"] != "wait");
    // Another word for it, which models write now and then.
    for step in all.iter_mut().filter(|step| step["action"] == "look") {
        step["action"] = "screenshot".into();
    }
    // Words written as a step of their own are the words of the call.
    if let Some(said) = all.pop_if(|step| step["action"] == "say") {
        let words = ["say", "text"].iter().find_map(|key| said.get(*key));
        if whole.iter().all(|(name, _)| *name != "say") {
            whole.extend(words.map(|words| ("say", words.clone())));
        }
    }
    if all.is_empty() {
        return Some(Err("say and wait go with an action, not alone"));
    }
    if all.iter().filter_map(presses).any(|n| n > MOST_PRESSES) {
        return Some(Err("too many presses in one step: at most 50"));
    }
    let mut all: Vec<Value> = all.into_iter().flat_map(each_press).collect();
    let last = all.len() - 1;
    let draws = draws(&all);
    for (i, step) in all.iter_mut().enumerate() {
        let Some(step) = step.as_object_mut() else {
            return Some(Err("a step is an object with an action"));
        };
        // The steps after it were planned without what it shows.
        if i != last && step.get("action").is_some_and(|a| a == "screenshot") {
            return Some(Err(
                "look at the screen in a call of its own, then plan from what it shows",
            ));
        }
        if draws {
            step.insert(ONE.into(), true.into());
        }
        if i == last {
            if draws {
                step.insert("question".into(), json!(DRAWN));
            }
            for (name, value) in whole
                .iter()
                .filter(|(name, _)| !draws || ["question", "attach"].contains(name))
            {
                step.entry(*name).or_insert_with(|| value.clone());
            }
        }
    }
    Some(Ok(all))
}

/// A step, and those that stand in a `then` of its own: they come right after it.
fn unfold(step: &Value, all: &mut Vec<Value>) {
    let mut step = step.clone();
    let then = step.as_object_mut().and_then(|step| step.remove("then"));
    all.push(step);
    for next in then.iter().filter_map(Value::as_array).flatten() {
        unfold(next, all);
    }
}

pub(in crate::infra) fn draws(all: &[Value]) -> bool {
    let drags = |step: &&Value| step["action"] == "drag";
    all.iter().filter(drags).count() >= DRAWS
        || all
            .iter()
            .any(|step| by_curves(step) || step["drawn"] == true)
}

pub(super) fn by_curves(step: &Value) -> bool {
    step["path"].is_string() || step["action"] == "sign"
}

fn each_press(mut step: Value) -> Vec<Value> {
    let Some(times) = presses(&step) else {
        return vec![step];
    };
    if let Some(step) = step.as_object_mut() {
        step.remove("amount");
    }
    vec![step; times as usize]
}

/// `press right` done 19 times over is one line.
fn told(done: &[Value]) -> Vec<Value> {
    done.chunk_by(|a, b| a == b)
        .map(|same| match (same, same[0].as_str()) {
            ([_, _, ..], Some(step)) => json!(format!("{step}, {} times", same.len())),
            _ => same[0].clone(),
        })
        .collect()
}

/// One step at a time, without looking for a list again.
struct One<'a>(&'a ComputerUseTool);

#[async_trait]
impl ToolExecutor for One<'_> {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        self.0.run(args, ctx).await
    }
}

impl ComputerUseTool {
    /// One call: a single action, or a list of them.
    pub(super) async fn asked(
        &self,
        args: Value,
        ctx: &ToolContext,
    ) -> Result<String, RegentError> {
        match steps(&args) {
            None => self.run(args, ctx).await,
            Some(Ok(all)) if draws(&all) => {
                let result = run(&One(self), all, ctx).await?;
                let mut result: Value = serde_json::from_str(&result).unwrap_or_default();
                result["look_first"] = json!(LOOK_FIRST);
                Ok(result.to_string())
            }
            Some(Ok(all)) => run(&One(self), all, ctx).await,
            Some(Err(why)) => Ok(tool_error_json(why)),
        }
    }
}

/// Runs them on `tool`, one after the other. The answer is that of the last
/// one that ran, with what was done before it and how many never were.
pub(in crate::infra) async fn run(
    tool: &dyn ToolExecutor,
    all: Vec<Value>,
    ctx: &ToolContext,
) -> Result<String, RegentError> {
    let shared = ctx.steps().cloned().unwrap_or_default();
    let after = ctx.steps().is_some_and(Steps::more_follow);
    let count = all.len();
    let mut done: Vec<Value> = Vec::new();
    for (i, step) in all.into_iter().enumerate() {
        let more = i + 1 < count;
        let ctx = ctx.clone().with_steps(shared.then(more || after));
        let said = tool.execute(step, &ctx).await?;
        let mut result: Value = serde_json::from_str(&said).unwrap_or(json!({ "note": said }));
        let stopped = result.get("error").is_some() || result.get("not_done").is_some();
        if stopped || !more {
            result["steps_done"] = json!(told(&done));
            if more {
                result["steps_never_done"] = json!(count - i - 1);
            }
            return Ok(result.to_string());
        }
        done.push(result["action"].take());
    }
    Ok(tool_error_json("no steps"))
}

#[cfg(test)]
#[path = "tests/list.rs"]
mod tests;
