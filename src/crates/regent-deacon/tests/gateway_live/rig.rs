//! A Regent home of its own, and the two real programs run over it: the gateway
//! and the engine the App and the terminal talk to. Nothing of this computer's
//! real Regent is in their environment.

use super::standins::{Model, Telegram, until};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use tempfile::TempDir;

/// The person every rig lets in.
pub const OWNER: i64 = 42;

pub struct Home {
    dir: TempDir,
}

/// config.yaml with one provider, `alpha`, at `model`, and `more` after it.
pub fn config(model: &Model, more: &str) -> String {
    format!(
        "providers:
  alpha: {{ kind: openai, base_url: '{}', api_key_env: ALPHA_KEY, models: [small, large] }}
agents_defaults:
  primary: {{ provider: alpha, model: small }}
  auto_fallback: false
memory: {{ embeddings: false }}
{more}
",
        model.server.url()
    )
}

impl Home {
    /// `settings` is what `.env` holds.
    pub fn new(config: &str, settings: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.yaml"), config).unwrap();
        std::fs::write(dir.path().join(".env"), settings).unwrap();
        Self { dir }
    }

    /// One with a Telegram bot that the owner may talk to.
    pub fn with_bot(config: &str, telegram: &Telegram) -> Self {
        let server = telegram.server.url();
        let settings = format!(
            "ALPHA_KEY=made-up-alpha\nREGENT_TELEGRAM_TOKEN=1:made-up\n\
             REGENT_TELEGRAM_API_URL={server}\nREGENT_TELEGRAM_ALLOWED_USERS={OWNER}\n"
        );
        Self::new(config, &settings)
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// `program` with only what it needs from this computer.
    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.env_clear().current_dir(self.path());
        for name in [
            "SystemRoot",
            "windir",
            "ComSpec",
            "PATH",
            "TEMP",
            "TMP",
            "LANG",
        ] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        for name in [
            "USERPROFILE",
            "HOME",
            "APPDATA",
            "LOCALAPPDATA",
            "XDG_CONFIG_HOME",
        ] {
            command.env(name, self.path());
        }
        command
            .env("REGENT_HOME", self.path())
            .env("REGENT_NO_UPDATE_CHECK", "1")
            .env("REGENT_COMPUTER_USE", "0")
            // The gateway is the one beside the engine, in both programs.
            .stderr(Stdio::null());
        command
    }

    /// The gateway in the foreground, once it answers.
    pub fn gateway(&self) -> Running {
        let running = self.gateway_starting();
        until("the gateway to run", || {
            self.file().contains("\"running\"").then_some(())
        });
        running
    }

    pub fn gateway_starting(&self) -> Running {
        let log = std::fs::File::create(self.path().join("gateway-out.log")).unwrap();
        let mut command = self.command(env!("CARGO_BIN_EXE_regent-gateway"));
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log);
        Running(command.spawn().unwrap())
    }

    /// A program of ours that is no gateway: an engine that waits for a client.
    pub fn gateway_like_program(&self) -> Running {
        let mut command = self.command(env!("CARGO_BIN_EXE_regent-deacon"));
        command
            .arg("--keepalive")
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        Running(command.spawn().unwrap())
    }

    /// What the gateway says about itself.
    pub fn file(&self) -> String {
        std::fs::read_to_string(self.path().join("gateway.pid")).unwrap_or_default()
    }

    pub fn engine(&self) -> Engine {
        let mut command = self.command(env!("CARGO_BIN_EXE_regent-deacon"));
        let log = tempfile::NamedTempFile::new().unwrap();
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        command.stderr(log.reopen().unwrap());
        let mut child = command.spawn().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if tx
                    .send(serde_json::from_str(&line).unwrap_or_default())
                    .is_err()
                {
                    return;
                }
            }
        });
        Engine {
            input: child.stdin.take(),
            child: Running(child),
            lines,
            next: 0,
            log,
        }
    }
}

/// A program of ours, gone when the test is.
pub struct Running(pub Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `regent-deacon` as a client has it: requests in, answers out.
pub struct Engine {
    input: Option<ChildStdin>,
    child: Running,
    lines: Receiver<Value>,
    next: u64,
    /// What it says about itself, for when it doesn't answer.
    log: tempfile::NamedTempFile,
}

impl Engine {
    pub fn ask(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next += 1;
        let request =
            json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params});
        writeln!(self.input.as_mut().unwrap(), "{request}").unwrap();
        loop {
            let line = self.lines.recv_timeout(Duration::from_secs(40));
            let line = line.unwrap_or_else(|why| {
                let log = std::fs::read_to_string(self.log.path()).unwrap_or_default();
                panic!("no answer to {method}: {why}\n{log}")
            });
            if line["id"] != self.next {
                continue;
            }
            return match line.get("result") {
                Some(result) => Ok(result.clone()),
                None => Err(line["error"]["message"].to_string()),
            };
        }
    }

    pub fn gateway(&mut self, change: Value) -> Value {
        self.ask("gateway.set", change).unwrap()
    }

    pub fn status(&mut self) -> Value {
        self.ask("gateway.status", json!({})).unwrap()
    }

    /// A chat of the owner's own, as the App opens one.
    pub fn says(&mut self, text: &str) {
        let chat = self.ask("session.create", json!({})).unwrap();
        let turn = json!({"session_id": chat["session_id"], "text": text});
        self.ask("prompt.submit", turn).unwrap();
    }

    /// Hangs up, as a closing App does, and waits for the output to end. False
    /// when something else still holds it.
    pub fn hang_up(mut self) -> bool {
        drop(self.input.take());
        let _ = self.child.0.wait();
        let ended = |lines: &Receiver<Value>| loop {
            match lines.recv_timeout(Duration::from_secs(5)) {
                Ok(_) => {}
                Err(error) => return error == std::sync::mpsc::RecvTimeoutError::Disconnected,
            }
        };
        ended(&self.lines)
    }
}
