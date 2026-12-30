//! `/create`: the instruction that makes a Motion, Mockup or Prototype project.
//! Pure text; the tools (`create_project`, `export_project`) and the `create`
//! skill do the work.

const KINDS: [&str; 3] = ["motion", "mockup", "prototype"];

/// `/create <brief>` or `/create from <path> as <kind>`; `rest` is what
/// followed the command.
pub(super) fn create_prompt(rest: &str) -> String {
    if rest.is_empty() {
        return only_say(
            "Say what to make: /create <brief>, or /create from <file.html> as motion|mockup|prototype.",
        );
    }
    match from_file(rest) {
        Some((path, kind)) if KINDS.contains(&kind.to_ascii_lowercase().as_str()) => {
            let kind = kind.to_ascii_lowercase();
            make(
                &format!("the file {path}, converted to a {kind}"),
                &format!(
                    "The kind is {kind}. read_file {path} first, then convert it: keep its \
                     look and content, and make it follow the `create` skill's composition \
                     format."
                ),
            )
        }
        Some((_, kind)) => only_say(&format!(
            "'{kind}' is not a kind. Use motion, mockup or prototype."
        )),
        None => make(
            rest,
            "Pick the kind that fits the brief if it doesn't name one: motion for \
             something that plays over time, mockup for static screens, prototype for \
             something a person clicks, types in and gets answers from.",
        ),
    }
}

/// `from <path> as <kind>`: the path is one word or "quoted", the kind one word.
fn from_file(rest: &str) -> Option<(&str, &str)> {
    let after = rest.strip_prefix("from")?;
    let after = after.strip_prefix(char::is_whitespace)?.trim_start();
    let (path, tail) = match after.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"')?,
        None => after.split_once(char::is_whitespace)?,
    };
    let kind = tail.trim().strip_prefix("as")?;
    let kind = kind.strip_prefix(char::is_whitespace)?.trim();
    (!path.is_empty() && !kind.is_empty() && !kind.contains(char::is_whitespace))
        .then_some((path, kind))
}

fn only_say(line: &str) -> String {
    format!("Reply with exactly this line and do nothing else: {line}")
}

fn make(what: &str, kind_step: &str) -> String {
    format!(
        "Make a Regent Create project from: {what}\n\n\
         1. load_tools([\"create_project\",\"export_project\"]), then read the `create` \
         skill with skill_view and follow it.\n\
         2. {kind_step}\n\
         For motion, include a synchronized soundtrack unless silence is requested. Prefer \
         supplied audio or local find_sounds assets in composition.json. Otherwise implement \
         window.__regentSound as an async function returning an OfflineAudioContext AudioBuffer \
         with original, scene-appropriate sound. Do not purchase or download audio.\n\
         For a prototype, first read the skill's `references/prototypes.md` (skill_view with \
         `path`): its buttons, forms and lists have to work.\n\
         3. Write the project with create_project. If it returns an error, fix \
         exactly what it names and call it again; do not start over.\n\
         4. Unless this is the Regent Desktop app (it opens the project in its Create \
         page by itself), also call export_project, for a prototype with format \"html\", else \
         with preset \"preview\", and give the user the file path.\n\
         5. Reply with the project name, its kind, and one line on what it shows."
    )
}
