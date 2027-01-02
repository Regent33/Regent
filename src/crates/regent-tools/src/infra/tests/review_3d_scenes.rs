//! Small scenes with one fault each, and clean ones, against the real Blender:
//! `cargo test -p regent-tools --lib -- --ignored review_3d`. About two minutes.

use super::*;

/// The scene, and what has to be said about it.
const BROKEN: [(&str, &str, &str); 17] = [
    ("sunk", "faults", "deep in desk"),
    ("hovers", "faults", "1.5 cm off desk"),
    ("handle off", "faults", "3.0 mm off pot"),
    ("handle through", "faults", "goes right through pot"),
    ("inside out", "faults", "inside out"),
    ("partly flipped", "faults", "look inwards"),
    ("flicker", "faults", "flicker"),
    ("stretched", "faults", "isn't applied"),
    ("knob", "faults", "2.0 mm off cupboard"),
    ("hidden eye", "faults", "nobody can see it"),
    ("crates", "faults", "into each other"),
    ("black", "faults", "the picture is black"),
    ("burnt", "faults", "the picture is burnt out"),
    ("jump", "faults", "jumps 26.0 cm at frames 21"),
    ("dive", "faults", "into desk at frames"),
    ("one brick of 61", "never_touches", "piece 61"),
    ("one brick of 900", "notes", "900 loose pieces"),
];
const CLEAN: [&str; 5] = [
    "clean creature",
    "clean table",
    "clean lamp",
    "clean loop",
    "clean walk",
];

fn build(work: &Path) {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/infra/tests");
    let made = helper(find::blender().expect("Blender is here"))
        .args(["-b", "--factory-startup", "--python-exit-code", "1"])
        .arg("--python")
        .arg(scripts.join("review_3d_scenes.py"))
        .arg("--")
        .arg(work)
        .output();
    assert!(made.unwrap().status.success());
}

#[tokio::test]
#[ignore = "needs Blender on this computer"]
async fn review_3d_finds_what_was_planted_and_leaves_clean_scenes_alone() {
    let (_root, work, ctx) = jailed();
    build(&work);
    for (scene, key, words) in BROKEN {
        let found = ask(json!({"file": format!("{scene}.blend")}), &ctx).await;
        assert!(found[key].to_string().contains(words), "{scene}: {found}");
    }
    for scene in CLEAN {
        let found = ask(json!({"file": format!("{scene}.blend")}), &ctx).await;
        assert_eq!(found["faults"], json!([]), "{scene}: {found}");
        assert!(Path::new(found["last_look"].as_str().unwrap()).is_file());
    }
}

#[tokio::test]
#[ignore = "needs Blender on this computer"]
async fn review_3d_renders_and_goes_on_at_the_first_missing_frame() {
    let (_root, work, ctx) = jailed();
    build(&work);
    let args = json!({"file": "clean walk.blend", "render": "animation"});
    let done = ask(args.clone(), &ctx).await;
    assert_eq!(
        (&done["rendered_now"], &done["missing"]),
        (&json!(24), &json!(0))
    );
    let folder = work.join("render").join("clean walk");
    std::fs::remove_file(folder.join("0007.png")).unwrap();
    let done = ask(args, &ctx).await;
    assert_eq!(
        (&done["rendered_now"], &done["last_frame"]),
        (&json!(1), &json!(7))
    );
    assert!(folder.join("0007.png").is_file() && !folder.join("unfinished.png").exists());
    let still = json!({"file": "clean table.blend", "render": "still"});
    assert_eq!(ask(still, &ctx).await["rendered_now"], 1);
    assert!(work.join("render/clean table/0001.png").is_file());
    // Its own nodes would have written a picture there.
    let seen = ask(json!({"file": "clean table.blend"}), &ctx).await;
    assert!(seen["last_look"].is_string(), "{seen}");
    assert!(!work.join("elsewhere").exists());
}

#[tokio::test]
#[ignore = "needs Blender on this computer"]
async fn review_3d_puts_each_reference_beside_the_same_side_of_the_model() {
    let (_root, work, ctx) = jailed();
    build(&work);
    let args = json!({"file": "clean creature.blend", "reference": ["front.png", "side.png", "another.png"]});
    let found = ask(args, &ctx).await;
    let of = |i: usize, key: &str| found["references"][i][key].as_str().unwrap();
    let number = |text: &str| -> i32 {
        let digits = text.split(|c: char| !c.is_ascii_digit());
        digits.flat_map(str::parse).next().unwrap()
    };
    for (i, degrees, side) in [(0, 20, "+X"), (1, 90, "-X")] {
        assert!((number(of(i, "seen_from")) - degrees).abs() < 10, "{found}");
        assert!(of(i, "seen_from").contains(side), "{found}");
        assert!(number(of(i, "same_outline")) > 85, "{found}");
        assert!(Path::new(of(i, "details")).is_file());
    }
    assert!(number(of(2, "same_outline")) < 80, "{found}");
    // One picture, as it was called before there was a list.
    let found = ask(
        json!({"file": "clean creature.blend", "reference": "side.png"}),
        &ctx,
    )
    .await;
    assert!(number(found["references"][0]["same_outline"].as_str().unwrap()) > 85);
}
