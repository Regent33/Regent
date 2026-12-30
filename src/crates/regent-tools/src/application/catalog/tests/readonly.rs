//! Unit tests for `readonly` (file-size rule; #[path]).
use super::is_read_only;
use serde_json::json;

#[test]
fn only_reads_from_the_list_run() {
    assert!(is_read_only("current_time", &json!({})));
    assert!(is_read_only("read_file", &json!({"path": "a.txt"})));
    assert!(is_read_only(
        "computer_use",
        &json!({"action": "screenshot", "question": "q"})
    ));
    assert!(!is_read_only(
        "computer_use",
        &json!({"action": "click", "x": 1, "y": 2})
    ));
    assert!(!is_read_only("computer_use", &json!({})));
    // A look that carries more steps is not only a look.
    assert!(!is_read_only(
        "computer_use",
        &json!({"action": "screenshot", "then": [{"action": "click", "x": 1, "y": 2}]})
    ));
    assert!(!is_read_only("terminal", &json!({"command": "dir"})));
    assert!(!is_read_only(
        "write_file",
        &json!({"path": "a", "content": "b"})
    ));
}
