//! A made-up Codex: a script that answers as the real one does. Nothing here
//! uses anybody's plan.
use super::*;
use crate::infra::generation::Provider;
use crate::infra::generation::image_tool::ImageGenerationTool;
use crate::infra::generation::rig::{self, *};
use serde_json::json;

const DONE: &str = r#"{"type":"turn.completed"}"#;
const WITH_CHATGPT: &str = "Logged in using ChatGPT";

/// `signed_in`: what it says about its sign-in; `event`: its last line.
fn codex(home: &Path, signed_in: &str, event: &str) -> Codex {
    std::fs::write(home.join("made.png"), png()).unwrap();
    let start = r#"{"type":"thread.started","thread_id":"t-1"}"#;
    let (name, script) = if cfg!(windows) {
        let script = format!(
            "@echo off\r\nif \"%1\"==\"login\" (\r\necho {signed_in}\r\nexit /b 0\r\n)\r\n\
             echo %* > \"%CODEX_HOME%\\args.txt\"\r\nmore > \"%CODEX_HOME%\\asked.txt\"\r\n\
             md \"%CODEX_HOME%\\generated_images\\t-1\"\r\n\
             copy /y \"%CODEX_HOME%\\made.png\" \"%CODEX_HOME%\\generated_images\\t-1\\ig_1.png\" >nul\r\n\
             echo {start}\r\necho {event}\r\n"
        );
        ("codex.cmd", script)
    } else {
        let script = format!(
            "#!/bin/sh\nif [ \"$1\" = login ]; then echo '{signed_in}'; exit 0; fi\n\
             echo \"$@\" > \"$CODEX_HOME/args.txt\"\ncat > \"$CODEX_HOME/asked.txt\"\n\
             mkdir -p \"$CODEX_HOME/generated_images/t-1\"\n\
             cp \"$CODEX_HOME/made.png\" \"$CODEX_HOME/generated_images/t-1/ig_1.png\"\n\
             echo '{start}'\necho '{event}'\n"
        );
        ("codex", script)
    };
    let program = home.join(name);
    std::fs::write(&program, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    Codex {
        program: program.into(),
        home: home.to_owned(),
    }
}

#[tokio::test]
async fn a_picture_on_the_plan_is_saved_like_any_other_and_costs_no_money() {
    let fake = Fake::new(|_, _, _| Reply::HangUp).await;
    let home = tempfile::tempdir().unwrap();
    let mut setup = setup(chosen(Provider::ChatGpt, ""), &fake);
    setup.codex = codex(home.path(), WITH_CHATGPT, DONE);
    // Nobody who pays: it isn't asked about as a purchase.
    let person = std::sync::Arc::new(Person::default());
    let (_dir, ctx) = rig::session(&person);
    let args = json!({"prompt": "A red house\n& a \"tree\"", "size": "1024x1024"});
    let made = call(&ImageGenerationTool { setup }, args, &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert_eq!(made["provider"], "chatgpt");
    assert!(made["cost"].as_str().unwrap().contains("ChatGPT plan"));
    assert_eq!(
        std::fs::read(made["path"].as_str().unwrap()).unwrap(),
        png()
    );
    assert!(person.asked().is_empty() && fake.lines().is_empty());
    // The wish goes in as text, never as part of a command.
    let read = |name: &str| std::fs::read_to_string(home.path().join(name)).unwrap();
    assert!(read("asked.txt").contains("& a \"tree\""));
    assert!(read("asked.txt").contains("1024x1024"));
    let args = read("args.txt");
    assert!(
        args.contains("--sandbox read-only") && !args.contains("house"),
        "{args}"
    );
}

#[tokio::test]
async fn without_a_chatgpt_sign_in_nothing_is_asked_for() {
    let home = tempfile::tempdir().unwrap();
    // A key would be billed.
    let with_a_key = codex(home.path(), "Logged in using an API key", DONE);
    let refused = with_a_key.picture("A house", None).await.unwrap_err();
    assert_eq!(refused, NOT_SIGNED_IN);
    assert!(!home.path().join("asked.txt").exists());

    let limit = r#"{"type":"turn.failed","error":{"message":"You have hit your usage limit."}}"#;
    let used_up = codex(home.path(), WITH_CHATGPT, limit);
    let refused = used_up.picture("A house", None).await.unwrap_err();
    assert_eq!(refused, "You have hit your usage limit.");

    let gone = Codex {
        program: home.path().join("no-codex").into(),
        home: home.path().to_owned(),
    };
    let refused = gone.picture("A house", None).await.unwrap_err();
    assert_eq!(refused, NOT_HERE);
}
