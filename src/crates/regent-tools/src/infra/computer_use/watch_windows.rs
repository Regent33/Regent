//! Lets go of what Regent holds down when Regent itself is killed. A held key
//! outlives the program that pressed it, and the App ends the engine without
//! a word (`kill`), so nothing in this program could do it. A small script
//! waits at the end of a pipe: told "done" it does nothing; when the pipe
//! breaks first, it lets go.

use super::plan::Event;
use crate::infra::child::prep_std;
use std::io::Write;
use std::process::{Child, Command, Stdio};

pub(super) struct Watch(Option<Child>);

impl Watch {
    /// Watches over `up`, the events that let go of everything.
    pub(super) fn over(up: &[Event]) -> Self {
        let free: String = up.iter().filter_map(|e| free(*e)).collect();
        Self::doing(&format!(
            "Add-Type -Name F -Namespace R -MemberDefinition '[DllImport(\"user32.dll\")] public \
             static extern void keybd_event(byte k,byte s,uint f,System.UIntPtr e); \
             [DllImport(\"user32.dll\")] public static extern void mouse_event(uint f,int x,int y,\
             uint d,System.UIntPtr e);'; $z=[UIntPtr]::Zero; {free}"
        ))
    }

    fn doing(act: &str) -> Self {
        let script = format!("if ([Console]::In.ReadLine() -ne 'done') {{ {act} }}");
        let mut command = Command::new("powershell");
        command
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // Without it the hold is as safe as this program is.
        let child = prep_std(&mut command).spawn();
        Self(
            child
                .inspect_err(|e| tracing::warn!(%e, "no watch over a held key"))
                .ok(),
        )
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(mut pipe) = self.0.take().and_then(|mut child| child.stdin.take()) {
            let _ = pipe.write_all(b"done\n");
        }
    }
}

/// The command that lets go of one key or button.
fn free(up: Event) -> Option<String> {
    use super::contract::Button;
    const KEY_UP: u32 = 2;
    Some(match up {
        Event::Key { vk, down: false } => {
            let how = KEY_UP | u32::from(super::keys::extended(vk));
            format!("[R.F]::keybd_event({vk},0,{how},$z); ")
        }
        Event::Button {
            button,
            down: false,
        } => {
            let (how, which) = match button {
                Button::Left => (0x4, 0),
                Button::Right => (0x10, 0),
                Button::Middle => (0x40, 0),
                Button::Back => (0x100, 1),
                Button::Forward => (0x100, 2),
            };
            format!("[R.F]::mouse_event({how},0,0,{which},$z); ")
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::time::{Duration, Instant};

    fn writing(file: &Path) -> Watch {
        Watch::doing(&format!(
            "Set-Content -LiteralPath '{}' let-go",
            file.display()
        ))
    }

    fn comes(file: &Path, within: Duration) -> bool {
        let began = Instant::now();
        while !file.exists() && began.elapsed() < within {
            std::thread::sleep(Duration::from_millis(50));
        }
        file.exists()
    }

    #[test]
    fn it_lets_go_only_when_this_program_ends_without_a_word() {
        let dir = tempfile::tempdir().unwrap();
        let (killed, ended) = (dir.path().join("killed"), dir.path().join("ended"));
        // Killed, Windows closes the program's end of the pipe, and no more.
        let mut watch = writing(&killed);
        drop(watch.0.take().unwrap().stdin.take());
        drop(writing(&ended));
        assert!(comes(&killed, Duration::from_secs(20)));
        assert!(!comes(&ended, Duration::from_secs(2)));
    }

    #[test]
    fn every_key_and_button_has_a_way_to_be_let_go() {
        let up = |vk| Event::Key { vk, down: false };
        assert!(free(up(0x57)).unwrap().contains("keybd_event(87,0,2,"));
        assert!(free(up(0x27)).unwrap().contains("keybd_event(39,0,3,"));
        let back = Event::Button {
            button: super::super::contract::Button::Back,
            down: false,
        };
        assert!(free(back).unwrap().contains("mouse_event(256,0,0,1,"));
        assert_eq!(free(Event::Move { x: 1, y: 1 }), None);
    }
}
