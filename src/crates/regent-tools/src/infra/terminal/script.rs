//! A script inside a command: `python - <<'PY'`, its lines, `PY`. A model writes
//! it like that everywhere, and cmd.exe can't read it: it runs the first line
//! and leaves out the rest. So on Windows the script goes along on that one line.
//! Every check has read the command as it was written by then. What it prints is
//! UTF-8, as Regent reads it: in a pipe Python would end with an error at a `✓`.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// cmd.exe takes 8,191 characters.
const LINE: usize = 8_000;

const TOO_LONG: &str = "This script is too long for one command in cmd.exe. Save it with \
    write_file and run the file.";

/// `command` as one line, when it hands Python a script. `None`: any other.
pub(super) fn on_one_line(command: &str) -> Option<Result<String, &'static str>> {
    let (first, rest) = command.trim().split_once('\n')?;
    let (starts, tag) = first.split_once("<<")?;
    let (tag, after) = {
        let tag = tag.trim_start_matches('-').trim();
        let end = tag.find(char::is_whitespace).unwrap_or(tag.len());
        (&tag[..end], tag[end..].trim())
    };
    let tag = tag.trim_matches(['\'', '"']);
    // `python`, `python -`, `cd x && py -3 - a b`: the script stands for the `-`.
    let words: Vec<&str> = starts.split_whitespace().collect();
    let python = words.iter().rposition(|word| is_python(word))?;
    let own = words[python + 1..]
        .iter()
        .take_while(|w| w.len() > 1 && w.starts_with('-'));
    let options = python + 1 + own.count();
    let given = match words.get(options) {
        Some(&"-") => &words[options + 1..],
        None => &[],
        Some(_) => return None,
    };
    let lines: Vec<&str> = rest.lines().collect();
    let end = lines.iter().position(|line| line.trim() == tag)?;
    let script = STANDARD.encode(lines[..end].join("\n"));
    let mut line = words[..options].join(" ");
    line.push_str(&format!(
        " -c \"import base64,sys;[s.reconfigure(encoding='utf-8')for s in(sys.stdout,sys.stderr)];exec(compile(base64.b64decode('{script}'),'script','exec'))\""
    ));
    for more in given
        .iter()
        .copied()
        .chain([after])
        .filter(|w| !w.is_empty())
    {
        line.push(' ');
        line.push_str(more);
    }
    for more in lines[end + 1..]
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
    {
        line.push_str(" & ");
        line.push_str(more);
    }
    Some(if line.len() > LINE {
        Err(TOO_LONG)
    } else {
        Ok(line)
    })
}

fn is_python(word: &str) -> bool {
    let name = word
        .trim_matches('"')
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(word);
    let name = name.strip_suffix(".exe").unwrap_or(name);
    name == "py"
        || name
            .strip_prefix("python")
            .is_some_and(|v| v.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What Python is given, and the line around it.
    fn read(command: &str) -> (String, String) {
        let line = on_one_line(command).expect("a script").expect("short");
        let (before, rest) = line.split_once("b64decode('").unwrap();
        let (script, after) = rest.split_once("')").unwrap();
        let script = String::from_utf8(STANDARD.decode(script).unwrap()).unwrap();
        (script, format!("{before}…{after}"))
    }

    #[test]
    fn a_script_goes_along_on_one_line_with_all_its_quotes() {
        let (script, line) =
            read("python - <<'PY'\nx = \"a 'b' %PATH% ^&\"\nif x:\n    print(x)\nPY\n");
        assert_eq!(script, "x = \"a 'b' %PATH% ^&\"\nif x:\n    print(x)");
        assert_eq!(
            line,
            "python -c \"import base64,sys;[s.reconfigure(encoding='utf-8')for s in(sys.stdout,sys.stderr)];exec(compile(base64.…,'script','exec'))\""
        );
        let (script, line) =
            read("cd a && py -3 - one two <<EOF > out.txt\nprint(1)\nEOF\ntype out.txt");
        assert_eq!(script, "print(1)");
        assert!(line.starts_with("cd a && py -3 -c \""), "{line}");
        assert!(
            line.ends_with(" one two > out.txt & type out.txt"),
            "{line}"
        );
        assert_eq!(read("C:\\py\\python3.12.exe <<-'X'\n1\nX").0, "1");
    }

    #[test]
    fn anything_else_is_left_as_it_is() {
        for command in [
            "echo 1 << 2",
            "python tidy.py\npython check.py",
            "python tidy.py <<'IN'\n1\nIN",
            "cat <<'A'\nx\nA",
            "python - <<'PY'\nprint(1)",
        ] {
            assert!(on_one_line(command).is_none(), "{command}");
        }
        let long = format!("python - <<'PY'\n{}\nPY", "x = 1\n".repeat(2_000));
        assert_eq!(on_one_line(&long), Some(Err(TOO_LONG)));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn cmd_runs_it() {
        use crate::domain::contracts::{DenyAll, ToolExecutor};
        let ctx = crate::ToolContext::new(std::env::temp_dir(), std::sync::Arc::new(DenyAll));
        let command = "python - <<'PY'\nfor n in (1, 2):\n    print('%d \"& | < ✓' % n)\nPY";
        let out = super::super::TerminalTool::default()
            .execute(serde_json::json!({ "command": command }), &ctx)
            .await
            .unwrap();
        if out.contains("not recognized") {
            return; // no Python here
        }
        assert!(out.contains("1 \"& | < ✓\n2 \"& | < ✓"), "{out}");
    }
}
