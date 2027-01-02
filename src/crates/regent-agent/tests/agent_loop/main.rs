//! E2E agent-loop behavior with a scripted provider, a real tool catalog,
//! and a real on-disk store: prompt → parallel tool calls → final answer,
//! plus the harness stop conditions (budget, interrupt) and session resume.
//! One test binary; the cases live in per-behavior modules.

mod agents_of_a_turn;
mod ahead;
mod commands;
mod constitution;
mod context_notes;
mod context_notes_moves;
mod day_limit;
mod early_steps;
mod early_tools;
mod goes_on;
mod head_start;
mod helpers;
mod interrupts;
mod loop_guard;
mod prefetch;
mod project_look;
mod provider_switch;
mod resume;
mod rewind;
mod shown;
mod side_models;
mod spoken_point;
mod steps;
mod turn_flow;
mod turn_recovery;
mod turn_repairs;
mod ultra;
mod ultra_agents;
