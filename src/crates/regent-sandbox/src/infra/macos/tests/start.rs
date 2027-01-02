use super::*;
use std::path::PathBuf;

#[test]
fn the_profile_and_the_command_are_arguments_never_parts_of_a_script() {
    let pr = Profile {
        text: "(version 1)".into(),
        params: vec![(
            "P0".into(),
            PathBuf::from("/Users/u/we\"ird) (allow default"),
        )],
    };
    let args = arguments(&pr, "echo \"$HOME\"; exit 3");
    let args: Vec<&str> = args.iter().map(|a| a.to_str().unwrap()).collect();
    let rest = [
        "regent",
        "/usr/bin/sandbox-exec",
        "-p",
        "(version 1)",
        "-D",
        "P0=/Users/u/we\"ird) (allow default",
        "/bin/sh",
        "-c",
        "echo \"$HOME\"; exit 3",
    ];
    assert_eq!(args[0], "-c");
    assert_eq!(args[1], WATCHED);
    assert_eq!(args[2..], rest);
}

#[test]
fn java_is_told_only_when_it_may_ask_a_server() {
    let named = |on| variables(on).any(|(name, _)| name == "JAVA_TOOL_OPTIONS");
    assert!(named(true) && !named(false));
    assert!(variables(false).any(|(name, _)| name == "CHOKIDAR_USEPOLLING"));
}
