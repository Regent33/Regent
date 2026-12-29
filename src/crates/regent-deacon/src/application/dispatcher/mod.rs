//! JSON-RPC 2.0 method router, one method per line: each has a `*_ops` module.
mod agent_notes_ops;
mod agents_ops;
mod anywhere_ops;
mod artifacts_create;
mod artifacts_mime;
mod artifacts_ops;
mod aside_ops;
mod attachment_ops;
mod board_routes;
mod call_listen_ops;
pub(super) mod call_voice_ops;
mod code_ops;
mod config_follow;
pub mod config_ops;
mod config_write;
mod create_ops;
mod cron_edit_ops;
mod cron_ops;
mod door;
mod env_ops;
mod facts;
mod gatekeeper_ledger_ops;
mod gatekeeper_ops;
mod gatekeeper_probe_ops;
mod git_ops;
mod image_ops;
mod image_preview;
mod instant_ops;
mod job_ops;
mod kanban_ops;
mod key_migration;
mod key_migration_list;
mod library_ops;
mod live_voice;
mod logs_ops;
mod made;
mod mcp_ops;
mod memory_ops;
mod model_ops;
mod mom_ops;
mod persona_ops;
mod profile_ops;
pub(crate) mod prompt_ops;
mod providers_ops;
mod pty_ops;
mod safety_log;
mod sandbox_ops;
mod sandbox_vm;
mod screen_ops;
mod session_admin_ops;
mod session_ops;
mod session_talk_ops;
mod skills_ops;
mod status_ops;
mod voice_ops;
mod voice_set_ops;
mod voice_weights_ops;
mod workspace_ops;
use crate::domain::entities::{RpcRequest, ok_response};
pub use wiring::{ConfigReload, Dispatcher};

impl Dispatcher {
    pub async fn handle(&self, req: RpcRequest) {
        if self.refused(&req) {
            return;
        }
        self.follow_config_file();
        self.note_change(&req);
        match req.method.as_str() {
            "health" => self.health_result(req),
            "version" => self.version_result(req),
            "update.status" => self.update_status(req),
            "status.get" => self.status_get(req).await,
            "gateway.status" => self.gateway_status(req).await,
            "gateway.set" => self.gateway_set(req).await,
            "insights.get" => self.used_request(req),
            "usage.get" => self.used_request(req),
            "persona.get" => self.persona_get(req),
            "persona.set" => self.persona_set(req),
            "profile.list" => self.profile_list(req),
            "profile.create" => self.profile_create(req),
            "profile.switch" => self.profile_switch(req),
            "profile.rename" => self.profile_rename(req),
            "profile.delete" => self.profile_delete(req),
            "picture.list" => self.picture_list(req),
            "picture.set" => self.picture_set(req).await,
            m if m.starts_with("kanban.") || m.starts_with("agents.") => self.board_request(req),
            "commands.list" => self.send(ok_response(req.id, model_ops::commands_list())),
            "skills.list" => self.skills_list(req),
            "skills.view" => self.skills_view(req),
            "skills.create" => self.skills_create(req),
            "skills.opt_out" => self.skills_opt_out(req),
            "skills.opt_in" => self.skills_opt_in(req),
            "tools.list" => self.tools_list(req).await,
            "memory.pending" => self.memory_pending(req),
            "memory.approve" => self.memory_approve(req),
            "memory.reject" => self.memory_reject(req),
            "memory.list" => self.memory_list(req),
            "memory.graph" => self.memory_graph(req),
            "memory.pin" => self.memory_pin(req),
            "memory.unpin" => self.memory_unpin(req),
            "memory.forget" => self.memory_forget(req),
            "library.add" => self.library_add(req),
            "library.list" => self.library_list(req),
            "library.show" => self.library_show(req),
            "library.graph" => self.library_graph(req),
            "library.check" => self.library_check(req),
            "model.get" => self.model_get(req),
            "model.list" => self.model_list(req),
            "model.set" => self.model_set(req),
            m if m.starts_with("providers.") || m.starts_with("chatgpt.") => {
                self.providers_request(req);
            }
            "generation.local" => self.generation_local(req),
            "mom.run" => self.mom_run(req),
            "gatekeeper.status" => self.gatekeeper_status(req),
            "gatekeeper.set" => self.gatekeeper_set(req),
            "gatekeeper.test" => self.gatekeeper_test(req),
            "gatekeeper.bench" => self.gatekeeper_bench(req),
            "gatekeeper.ledger" => self.gatekeeper_ledger(req),
            "gatekeeper.why" => self.gatekeeper_why(req),
            "gatekeeper.label" => self.gatekeeper_label(req),
            "gatekeeper.report" => self.gatekeeper_report(req),
            "config.get" => self.config_get(req),
            "config.set" => self.config_set(req),
            "env.list" => self.env_list(req),
            "env.set" => self.env_set(req),
            "env.unset" => self.env_unset(req),
            "env.activate" => self.env_activate(req),
            "env.check" => self.env_check(req),
            "keys.migrations" => self.keys_migrations(req),
            "keys.move" => self.keys_move(req),
            "voice.status" => self.voice_status(req),
            "voice.models" => self.voice_models(req),
            "voice.set" => self.voice_set(req),
            "voice.live" => self.live_voice(req),
            "voice.live_set" => self.live_voice(req),
            "voice.call_voice" => self.call_voice_get(req),
            "voice.call_voice_set" => self.call_voice_set(req),
            "voice.gender" => self.voice_gender(req),
            "voice.gender_set" => self.voice_gender_set(req),
            "voice.call_listen" => self.call_listen_get(req),
            "voice.call_listen_set" => self.call_listen_set(req),
            "voice.call_listen_test" => self.call_listen_test(req),
            "voice.anywhere" => self.anywhere_get(req),
            "voice.anywhere_set" => self.anywhere_set(req),
            "voice.call_voice_test" => self.call_voice_test(req),
            "voice.voices" => self.call_voices_list(req),
            "voice.ensure_models" => self.voice_ensure_models(req).await,
            "voice.test" => self.voice_test(req).await,
            "cron.list" => self.cron_list(req),
            "cron.add" => self.cron_add(req),
            "cron.remove" => self.cron_remove(req),
            "cron.set_enabled" => self.cron_set_enabled(req),
            "cron.run" => self.cron_run(req),
            "cron.edit" => self.cron_edit(req),
            "job.list" => self.job_list(req),
            "job.get" => self.job_get(req),
            "job.diff" => self.job_diff(req),
            "job.undo" => self.job_undo(req),
            "job.cancel" => self.job_cancel(req),
            "job.steer" => self.job_ask(req),
            "job.pause" => self.job_ask(req),
            "job.resume" => self.job_ask(req),
            "session.create" => self.session_create(req).await,
            "session.resume" => self.session_resume(req).await,
            "session.list" => self.session_list(req),
            "session.history" => self.session_history(req),
            "session.export" => self.session_export(req),
            "session.search" => self.session_search(req),
            "session.rename" => self.session_rename(req),
            "session.pin" => self.session_pin(req),
            "session.archive" => self.session_archive(req),
            "session.delete" => self.session_delete(req).await,
            "session.backfill_titles" => self.session_backfill_titles(req),
            "import.list" => self.import_list(req),
            "import.start" => self.import_start(req),
            "import.undo" => self.import_undo(req),
            "context.budget" => self.context_budget(req).await,
            "profile.estimate" => self.profile_estimate(req).await,
            "profile.report" => self.profile_report(req).await,
            "prompt.submit" => self.prompt_submit(req),
            "attachment.put" => self.attachment_put(req),
            "artifacts.list" => self.artifacts_list(req),
            "artifacts.get" => self.artifacts_get(req),
            "artifacts.delete" => self.artifacts_delete(req),
            "create.list" => self.create_list(req),
            "create.archive" => self.create_manage(req),
            "create.delete" => self.create_manage(req),
            "create.get" => self.create_get(req),
            "create.restore" => self.create_restore(req),
            "create.export" => self.create_export(req),
            "image.get" => self.image_get(req).await,
            "workspace.get" => self.workspace_get(req).await,
            "workspace.set" => self.workspace_set(req).await,
            "pty.open" => self.pty_open(req).await,
            "pty.write" => self.pty_write(req),
            "pty.resize" => self.pty_resize(req),
            "pty.close" => self.pty_close(req),
            "logs.tail" => self.logs_tail(req).await,
            "logs.note" => self.logs_note(req),
            "workspace.tree" => self.workspace_tree(req).await,
            "workspace.read" => self.workspace_read(req).await,
            "workspace.write" => self.workspace_write(req).await,
            "workspace.create" => self.workspace_create(req).await,
            "git.status" => self.git_request(req),
            "git.diff" => self.git_request(req),
            "git.commit" => self.git_request(req),
            "git.push" => self.git_request(req),
            "connectors.list" => self.mcp_request(req).await,
            "mcp.list" => self.mcp_request(req).await,
            "mcp.edit" => self.mcp_request(req).await,
            "mcp.add" => self.mcp_request(req).await,
            "mcp.set" => self.mcp_request(req).await,
            "mcp.credential" => self.mcp_request(req).await,
            "mcp.authorize" => self.mcp_request(req).await,
            "mcp.finish" => self.mcp_request(req).await,
            "mcp.connect" => self.mcp_request(req).await,
            "mcp.disconnect" => self.mcp_request(req).await,
            "mcp.remove" => self.mcp_request(req).await,
            "sandbox.vm_setup" => self.sandbox_vm(req).await,
            "sandbox.vm_remove" => self.sandbox_vm(req).await,
            "sandbox.status" => self.sandbox_status(req).await,
            "sandbox.set" => self.sandbox_set(req).await,
            "sandbox.allow" => self.sandbox_domain(req, true).await,
            "sandbox.deny" => self.sandbox_domain(req, false).await,
            "sandbox.unlabel" => self.sandbox_unlabel(req).await,
            "code.plan" => self.code_plan(req),
            "code.start" => self.code_start(req),
            "turn.interrupt" => self.turn_interrupt(req).await,
            "turn.instant" => self.turn_instant(req),
            "turn.ahead" => self.turn_instant(req),
            "turn.head_start" => self.turn_head_start(req),
            "turn.record" => self.turn_record(req),
            "screen.hidden" => self.screen_hidden(req),
            "session.prefetch" => self.session_prefetch(req),
            "session.rewind" => self.session_rewind(req),
            "session.aside" => self.session_aside(req),
            "session.steer" => self.session_talk(req),
            "session.branch" => self.session_talk(req),
            "session.files" => self.session_talk(req),
            "session.rollback" => self.session_talk(req),
            "approval.respond" => self.approval_respond(req).await,
            "question.respond" => self.question_respond(req).await,
            _ => self.unknown_method(req),
        }
    }
}
mod wiring;
