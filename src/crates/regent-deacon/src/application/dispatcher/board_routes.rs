//! The router's part for the board and the agents who work on it: its own
//! file, so `mod.rs` stays one screen per family (file-size rule).

use super::Dispatcher;
use crate::domain::entities::RpcRequest;

impl Dispatcher {
    #[rustfmt::skip]
    pub(super) fn board_request(&self, req: RpcRequest) {
        match req.method.as_str() {
            "kanban.create" => self.kanban_create(req),
            "kanban.list" => self.kanban_list(req),
            "kanban.show" => self.kanban_show(req),
            "kanban.edit" => self.kanban_edit(req),
            "kanban.assign" => self.kanban_assign(req),
            "kanban.set_status" => self.kanban_set_status(req),
            "kanban.start" => self.kanban_move(req, |s, id| s.kanban_start(id)),
            "kanban.stop" => self.kanban_move(req, |s, id| s.kanban_stop(id)),
            "kanban.accept" => self.kanban_move(req, |s, id| s.kanban_accept(id)),
            "kanban.remove" => self.kanban_move(req, |s, id| s.kanban_remove(id)),
            "kanban.archive" => self.kanban_move(req, |s, id| s.kanban_archive(id, true)),
            "kanban.unarchive" => self.kanban_move(req, |s, id| s.kanban_archive(id, false)),
            "kanban.send_back" => self.kanban_send_back(req),
            "kanban.tell" => self.kanban_tell(req),
            "agents.list" => self.agents_list(req),
            "agents.show" => self.agents_show(req),
            "agents.set" => self.agents_set(req),
            "agents.remove" => self.agents_remove(req),
            "agents.notes" => self.agents_notes(req),
            "agents.remember" => self.agents_remember(req),
            "agents.keep_note" => self.agents_keep_note(req),
            "agents.forget_note" => self.agents_forget_note(req),
            _ => self.unknown_method(req),
        }
    }
}
