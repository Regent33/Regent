//! Where a drag ends, written under the name of where it begins: `"x":490,
//! "y":376,"to_x":495,"y":381`. JSON keeps the last of two, so the beginning was
//! lost, and circles came out as flat lines (2026-12-28). And one other slip of
//! the pen that ended a whole list.

/// `args` with the second `x` or `y` of a step called what it is.
#[must_use]
pub fn tidy(args: &str) -> String {
    let mut out = String::with_capacity(args.len());
    // A step has no braces within it, and `then` begins one with a brace.
    for part in args.split_inclusive(['{', '}']) {
        out.push_str(&step(part));
    }
    out
}

fn step(part: &str) -> String {
    let mut part = part.to_owned();
    for (key, end) in [("\"x\"", "\"to_x\""), ("\"y\"", "\"to_y\"")] {
        let places: Vec<usize> = part
            .match_indices(key)
            .map(|(at, _)| at)
            .filter(|at| part[at + key.len()..].trim_start().starts_with(':'))
            .collect();
        if let [_, .., last] = places[..]
            && !part.contains(end)
        {
            part.replace_range(last..last + key.len(), end);
        }
    }
    // One key is called `key` now and then.
    if !part.contains("\"keys\"") {
        part = part
            .replace("\"key\":\"", "\"keys\":\"")
            .replace("\"key\": \"", "\"keys\": \"");
    }
    part
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_x_or_y_is_where_the_drag_ends() {
        for (written, meant) in [
            (
                r#"{"action":"drag","x":490,"y":376,"to_x":495,"y":381}"#,
                r#"{"action":"drag","x":490,"y":376,"to_x":495,"to_y":381}"#,
            ),
            (
                r#"{"action":"key","key":"f2"}"#,
                r#"{"action":"key","keys":"f2"}"#,
            ),
            (
                r#"{"x":1,"y":2,"then":[{"x":1,"y":2,"x":5,"y": 6},{"x":7,"y":8}]}"#,
                r#"{"x":1,"y":2,"then":[{"x":1,"y":2,"to_x":5,"to_y": 6},{"x":7,"y":8}]}"#,
            ),
        ] {
            assert_eq!(tidy(written), meant);
        }
        for right in [
            r#"{"x":1,"to_x":5,"y":3,"to_y":9}"#,
            r#"{"action":"key","keys":"y","y":3}"#,
            r#"{"action":"type","text":"{\"y\":1,\"y\":2}"}"#,
            "not json",
        ] {
            assert_eq!(tidy(right), right);
        }
    }
}
