//! Validate the host request before creating a guest process.
use std::collections::BTreeMap;
use std::sync::Mutex;

type Env = BTreeMap<String, String>;

pub fn workspace_path(path: &str) -> bool {
    (path == "/work" || path.starts_with("/work/"))
        && !path.contains(['\0', '\\'])
        && !path.split('/').any(|part| part == "..")
}

pub fn permitted(env: &Env, expected: &Env) -> bool {
    env == expected && env.get("HOME").is_some_and(|value| value == "/work")
}

/// Charge stdout and stderr against the same budget. Keep draining both
/// pipes after reaching the limit so a full pipe cannot stall the command.
pub struct Budget(Mutex<(usize, bool)>);

impl Budget {
    pub fn new(limit: usize) -> Self {
        Self(Mutex::new((limit, false)))
    }

    pub fn take(&self, requested: usize) -> usize {
        let mut state = self.0.lock().unwrap();
        let n = state.0.min(requested);
        state.0 -= n;
        state.1 |= n < requested;
        n
    }

    pub fn truncated(&self) -> bool {
        self.0.lock().unwrap().1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_guest_workspace_paths_are_accepted() {
        for path in ["/work", "/work/dir with spaces", "/work/sub/.hidden"] {
            assert!(workspace_path(path), "{path}");
        }
        for path in [
            "/",
            ".",
            "../work",
            "/work-sibling",
            "/work/../tmp",
            "/work/a/../../",
            "/work\\file",
            "/work/a\0b",
        ] {
            assert!(!workspace_path(path), "{path}");
        }
    }

    #[test]
    fn both_pipes_share_one_limit_and_truncate_only_once() {
        let cap = Budget::new(5);
        assert_eq!(cap.take(3), 3);
        assert_eq!(cap.take(3), 2);
        assert_eq!(cap.take(8192), 0);
        assert!(cap.truncated());
        let exact = Budget::new(4);
        assert_eq!(exact.take(4), 4);
        assert!(!exact.truncated());
    }

    #[test]
    fn identical_environment_only() {
        let env = std::collections::BTreeMap::from([("HOME".to_string(), "/work".to_string())]);
        assert!(permitted(&env, &env));
        for (name, value) in [("HOME", "/"), ("EXTRA", "bad")] {
            let mut bad = env.clone();
            bad.insert(name.into(), value.into());
            assert!(!permitted(&bad, &env));
        }
    }
}
