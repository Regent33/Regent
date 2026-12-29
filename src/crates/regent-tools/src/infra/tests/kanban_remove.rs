//! "Clear my board": asked once, told what goes, and only then gone.

use super::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use std::sync::{Arc, Mutex};

struct Says(ApprovalDecision, Mutex<Vec<String>>);

#[async_trait::async_trait]
impl ApprovalHandler for Says {
    async fn request(&self, _: &str, action: &str, _: &str) -> ApprovalDecision {
        self.1.lock().unwrap().push(action.to_owned());
        self.0.clone()
    }
}

fn board(titles: &[&str]) -> Store {
    let store = Store::open_in_memory().unwrap();
    for title in titles {
        store.create_task(title, "alpha", title, "").unwrap();
    }
    store
}

fn asked(answer: ApprovalDecision) -> (Arc<Says>, ToolContext) {
    let says = Arc::new(Says(answer, Mutex::default()));
    let ctx = ToolContext::new(std::env::temp_dir(), says.clone());
    (says, ctx)
}

fn left(store: &Store) -> usize {
    store.list_tasks("alpha", None).unwrap().len()
}

#[tokio::test]
async fn all_of_them_go_after_one_yes_that_names_them() {
    let store = board(&["a", "b", "c", "d", "e", "f", "g"]);
    let (says, ctx) = asked(ApprovalDecision::Approve);
    let said = remove(&store, "alpha", &json!({"all": true}), &ctx).await;
    assert!(said.contains("\"removed\":7"), "{said}");
    assert_eq!(left(&store), 0);
    let asked = says.1.lock().unwrap();
    assert_eq!(asked.len(), 1, "one question, not seven");
    assert!(asked[0].starts_with("delete 7 tasks: "), "{asked:?}");
    assert!(asked[0].ends_with(" and 2 more"), "{asked:?}");
}

#[tokio::test]
async fn a_no_and_an_unknown_id_delete_nothing() {
    let store = board(&["a", "b"]);
    let (_, ctx) = asked(ApprovalDecision::Deny);
    let said = remove(&store, "alpha", &json!({"ids": ["a"]}), &ctx).await;
    assert!(said.contains("nothing was deleted"), "{said}");
    let (says, ctx) = asked(ApprovalDecision::Approve);
    let said = remove(&store, "alpha", &json!({"ids": ["a", "zzz"]}), &ctx).await;
    assert!(said.contains("no task zzz"), "{said}");
    assert!(says.1.lock().unwrap().is_empty(), "nothing to ask about");
    let said = remove(&store, "alpha", &json!({}), &ctx).await;
    assert!(said.contains("needs ids"), "{said}");
    assert_eq!(left(&store), 2);
}
