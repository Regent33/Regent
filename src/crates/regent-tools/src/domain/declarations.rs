//! What a line of source code declares. Pure, by the look of the line: nothing
//! is started, nothing has to be installed, and a file that doesn't compile yet
//! is read as well. It misses what a compiler would know (a macro's output, a
//! name built at run time), and a caller says so.

use regex::Regex;
use std::sync::LazyLock;

/// File endings that are written alike, and what declares something in them:
/// `k` is the kind, `n` the name.
struct Language {
    ends: &'static [&'static str],
    lines: &'static [&'static str],
}

/// Words in front of a declaration in the languages that grew out of C.
macro_rules! before {
    ($rest:literal) => {
        concat!(
            r"^\s*(?:@\w+(?:\([^)]*\))?\s+)*(?:(?:public|private|protected|internal|static|final|abstract|sealed|open|",
            r"override|virtual|async|partial|data|inline|suspend|readonly|unsafe|extern|export|default|const|fileprivate|",
            r"mutating|lazy|external|late|implicit|case)\s+)*",
            $rest
        )
    };
}

const LANGUAGES: &[Language] = &[
    Language {
        ends: &["rs"],
        lines: &[
            r#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:(?:async|const|unsafe|extern(?:\s+"[^"]*")?)\s+)*(?P<k>fn|struct|enum|trait|type|mod|union|static|const)\s+(?:mut\s+)?(?P<n>[A-Za-z_]\w*)"#,
            r"^\s*(?P<k>macro_rules!)\s*(?P<n>\w+)",
        ],
    },
    Language {
        ends: &[
            "ts", "tsx", "js", "jsx", "mjs", "cjs", "mts", "cts", "vue", "svelte",
        ],
        lines: &[
            r"^\s*(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?P<k>function\*?|class|interface|type|enum|namespace)\s+(?P<n>[A-Za-z_$][\w$]*)",
            r"^\s*(?:export\s+)?(?P<k>const|let|var)\s+(?P<n>[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s*)?(?:function\b|\(|<|[A-Za-z_$][\w$]*\s*=>)",
            r"^export\s+(?P<k>const|let|var)\s+(?P<n>[A-Za-z_$][\w$]*)",
            r"^\s+(?:(?:public|private|protected|static|async|readonly|get|set|override)\s+)*(?P<k>\*?)(?P<n>#?[A-Za-z_$][\w$]*)\s*\([^;]*\)\s*(?::[^{;]+)?\{\s*$",
        ],
    },
    Language {
        ends: &["py", "pyi"],
        lines: &[r"^\s*(?:async\s+)?(?P<k>def|class)\s+(?P<n>\w+)"],
    },
    Language {
        ends: &["go"],
        lines: &[
            r"^(?P<k>func)\s+(?:\([^)]*\)\s*)?(?P<n>\w+)",
            r"^(?P<k>type|var|const)\s+(?P<n>\w+)",
        ],
    },
    Language {
        ends: &[
            "java", "kt", "kts", "cs", "swift", "scala", "dart", "groovy",
        ],
        lines: &[
            before!(
                r"(?P<k>class|interface|enum|record|struct|trait|object|protocol|extension|actor|func|fun|def|namespace|mixin|typedef)\s+(?P<n>\w+)"
            ),
            r"^\s*(?:@\w+(?:\([^)]*\))?\s+)*(?:(?:public|private|protected|internal|static|final|abstract|override|virtual|async|synchronized)\s+)+[\w<>\[\],.?\s]*?(?P<k>)(?P<n>\w+)\s*\([^;]*$",
        ],
    },
    Language {
        ends: &["c", "h", "cc", "cpp", "cxx", "hpp", "hh", "m", "mm"],
        lines: &[
            r"^\s*(?:typedef\s+)?(?:template\s*<[^>]*>\s*)?(?P<k>struct|class|enum(?:\s+class)?|union|namespace)\s+(?P<n>\w+)[^;]*$",
            r"^(?P<k>#define)\s+(?P<n>\w+)",
            r"^(?P<k>)[A-Za-z_][\w\s*&:<>,]*[\s*&](?P<n>[A-Za-z_~][\w:~]*)\s*\([^;]*$",
        ],
    },
    Language {
        ends: &["php"],
        lines: &[before!(
            r"(?P<k>function|class|interface|trait|enum)\s+&?(?P<n>\w+)"
        )],
    },
    Language {
        ends: &["rb", "rake"],
        lines: &[r"^\s*(?P<k>def|class|module)\s+(?:self\.)?(?P<n>[\w:]+[?!=]?)"],
    },
    Language {
        ends: &["ex", "exs"],
        lines: &[r"^\s*(?P<k>defmodule|defmacro|defp?|defstruct)\s+(?P<n>[\w.]+[?!]?)"],
    },
    Language {
        ends: &["lua"],
        lines: &[r"^\s*(?:local\s+)?(?P<k>function)\s+(?P<n>[\w.:]+)"],
    },
    Language {
        ends: &["sh", "bash", "zsh"],
        lines: &[r"^\s*(?P<k>(?:function\s+)?)(?P<n>[\w-]+)\s*\(\)\s*\{"],
    },
    Language {
        ends: &["ps1", "psm1"],
        lines: &[r"(?i)^\s*(?P<k>function|filter|class)\s+(?P<n>[\w:-]+)"],
    },
    Language {
        ends: &["sql"],
        lines: &[
            r#"(?i)^\s*create\s+(?:or\s+replace\s+)?(?:unique\s+)?(?P<k>table|view|function|procedure|index|trigger)\s+(?:if\s+not\s+exists\s+)?["`\[]?(?P<n>[\w.]+)"#,
        ],
    },
];

/// They look like the beginning of a method and aren't.
const NO_NAME: [&str; 12] = [
    "if",
    "for",
    "while",
    "switch",
    "catch",
    "return",
    "function",
    "else",
    "do",
    "with",
    "sizeof",
    "constructor",
];
/// Longer than that, a line was written by a program.
const LONGEST: usize = 400;

static PATTERNS: LazyLock<Vec<Vec<Regex>>> = LazyLock::new(|| {
    let read = |line: &&str| Regex::new(line).expect("a pattern of ours");
    LANGUAGES
        .iter()
        .map(|l| l.lines.iter().map(read).collect())
        .collect()
});

/// One declaration, where it stands and how it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub name: String,
    /// From 1.
    pub line: usize,
    pub text: String,
}

/// The language of a file with this ending, for [`declared_in`].
#[must_use]
pub fn language_of(ending: &str) -> Option<usize> {
    let ending = ending.to_ascii_lowercase();
    LANGUAGES
        .iter()
        .position(|l| l.ends.contains(&ending.as_str()))
}

/// What `text` declares, line by line.
#[must_use]
pub fn declared_in(language: usize, text: &str) -> Vec<Declaration> {
    let patterns = &PATTERNS[language];
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.len() > LONGEST || line.trim_start().starts_with(['/', '*']) {
            continue;
        }
        let named = patterns.iter().find_map(|p| p.captures(line)?.name("n"));
        let Some(name) = named.map(|n| n.as_str()).filter(|n| !NO_NAME.contains(n)) else {
            continue;
        };
        let words = line.trim().trim_end_matches(['{', ':', '=']).trim_end();
        found.push(Declaration {
            name: name.to_owned(),
            line: index + 1,
            text: words.chars().take(110).collect(),
        });
    }
    found
}

#[cfg(test)]
#[path = "tests/declarations.rs"]
mod tests;
