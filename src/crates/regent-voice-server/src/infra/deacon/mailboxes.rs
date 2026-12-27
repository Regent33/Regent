//! Each active call owns a receiver. Only successive turns of the same call
//! wait for one another, even while an approval card is open.
use super::*;
use std::sync::Weak;

pub(super) struct Inbox {
    tx: mpsc::UnboundedSender<RpcEvent>,
    pub(super) rx: Mutex<mpsc::UnboundedReceiver<RpcEvent>>,
    pub(super) prompt: AtomicI64,
}

#[derive(Default)]
pub(super) struct Mailboxes(StdMutex<HashMap<String, Weak<Inbox>>>);

impl Mailboxes {
    pub(super) fn open(&self, sid: &str) -> Arc<Inbox> {
        let mut calls = self.0.lock().unwrap();
        calls.retain(|_, entry| entry.strong_count() != 0);
        if let Some(inbox) = calls.get(sid).and_then(Weak::upgrade) {
            return inbox;
        }
        let (tx, rx) = mpsc::unbounded_channel();
        let inbox = Arc::new(Inbox {
            tx,
            rx: Mutex::new(rx),
            prompt: AtomicI64::new(0),
        });
        calls.insert(sid.to_owned(), Arc::downgrade(&inbox));
        inbox
    }

    pub(super) fn route(&self, event: RpcEvent) {
        let sid = match &event {
            RpcEvent::Credit(id, _)
            | RpcEvent::Delta(id, _)
            | RpcEvent::Question(id, _)
            | RpcEvent::Show(id, _)
            | RpcEvent::Waiting(id)
            | RpcEvent::Reply(id, _)
            | RpcEvent::End(id, _) => id,
            _ => return,
        };
        let calls = self.0.lock().unwrap();
        let target = if sid.is_empty() {
            // An older engine may omit the id. Never guess between two callers.
            let mut live = calls.values().filter_map(Weak::upgrade);
            let only = live.next();
            if live.next().is_some() {
                return;
            }
            only
        } else {
            calls.get(sid).and_then(Weak::upgrade)
        };
        if let Some(inbox) = target {
            inbox.tx.send(event).ok();
        }
    }

    pub(super) fn failed(&self, id: Option<i64>) {
        for (sid, entry) in self.0.lock().unwrap().iter() {
            let Some(inbox) = entry.upgrade() else {
                continue;
            };
            if id.is_some_and(|n| n != inbox.prompt.load(Ordering::Acquire)) {
                continue;
            }
            let reason = if id.is_some() {
                "The engine rejected the voice request. Please try again."
            } else {
                "deacon exited"
            };
            inbox
                .tx
                .send(RpcEvent::End(sid.clone(), Some(reason.into())))
                .ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn untagged_traffic_cannot_cross_windows_and_errors_reach_the_right_prompt() {
        let routes = Mailboxes::default();
        let a = routes.open("a");
        let b = routes.open("b");
        a.prompt.store(15, Ordering::Release);
        routes.route(RpcEvent::Delta("".into(), "ambiguous".into()));
        routes.failed(Some(15));
        assert!(matches!(
            a.rx.lock().await.try_recv(),
            Ok(RpcEvent::End(_, Some(_)))
        ));
        assert!(b.rx.lock().await.try_recv().is_err());
        routes.failed(None);
        assert!(matches!(
            b.rx.lock().await.try_recv(),
            Ok(RpcEvent::End(_, Some(_)))
        ));
    }
}
