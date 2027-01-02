//! The coding harness loop over `regent_agent::Agent`.

mod harness;

pub use harness::{
    Checkpoint, CodeHarness, CodeOutcome, NOTHING, Verifier, check_prompt, execute_prompt,
    fix_prompt, found_prompt, next_task_prompt, plan_prompt, task_prompt,
};
