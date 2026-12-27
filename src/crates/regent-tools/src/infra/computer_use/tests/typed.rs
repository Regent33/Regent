use crate::domain::steps::Steps;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::human;
use crate::infra::computer_use::rig::Rig;

const TYPE: &str = r#"{"action": "type", "text": "Hello there"}"#;

#[tokio::test]
async fn letters_that_never_arrived_are_told() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    for (reads, wrong) in [
        (Some("Dear Ana, Hello there"), false),
        (Some("Dear Ana, Helo thre"), true),
        // A canvas, a game, a password: nobody can read it back.
        (None, false),
    ] {
        *rig.desk.written.lock().unwrap() = reads.map(str::to_owned);
        let out = rig.act(TYPE, &Steps::default()).await;
        assert_eq!(out["ok"], true, "{out}");
        assert_eq!(out["box_reads"].is_string(), wrong, "{out}");
        assert_eq!(out["typed_differs"].is_string(), wrong, "{out}");
    }
}
