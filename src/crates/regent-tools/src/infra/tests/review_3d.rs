use super::*;
use crate::application::catalog::Step;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use regent_kernel::helper::helper;

#[path = "review_3d_scenes.rs"]
mod scenes;

struct Nobody;

#[async_trait]
impl ApprovalHandler for Nobody {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        panic!("looking at a file asks nobody")
    }
}

fn jailed() -> (tempfile::TempDir, PathBuf, ToolContext) {
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    let ctx = ToolContext::new_sandboxed(work.clone(), work.clone(), Arc::new(Nobody));
    (root, work, ctx)
}

async fn ask(args: Value, ctx: &ToolContext) -> Value {
    serde_json::from_str(&Review3dTool.execute(args, ctx).await.unwrap()).unwrap()
}

#[tokio::test]
async fn only_files_of_this_chat_and_only_the_right_kind() {
    let (root, work, ctx) = jailed();
    let elsewhere = root.path().join("theirs.blend");
    std::fs::write(&elsewhere, b"BLENDER").unwrap();
    std::fs::write(work.join("run.py"), b"x").unwrap();
    std::fs::write(work.join("a.blend"), b"BLENDER").unwrap();
    std::fs::write(work.join("a.png"), b"x").unwrap();
    for (args, why) in [
        (json!({}), "missing"),
        (json!({"file": elsewhere}), "outside"),
        (json!({"file": "run.py"}), "has to be a blend"),
        (json!({"file": "gone.blend"}), "there is no"),
        (
            json!({"file": "a.blend", "reference": "run.py"}),
            "has to be a png",
        ),
        (json!({"file": "a.blend", "before": elsewhere}), "outside"),
        (
            json!({"file": "a.blend", "reference": ["a.png", elsewhere]}),
            "outside",
        ),
        (
            json!({"file": "a.blend", "reference": vec!["a.png"; 5]}),
            "4 pictures at most",
        ),
    ] {
        let said = ask(args.clone(), &ctx).await;
        assert!(
            said["error"].as_str().unwrap().contains(why),
            "{args}: {said}"
        );
    }
}

#[test]
fn the_model_is_told_what_each_finding_asks_of_it() {
    for word in [
        "`faults`",
        "`never_touches`",
        "flies or hangs on purpose",
        "`last_look`",
    ] {
        assert!(NEXT.contains(word), "{word}");
    }
    assert!(
        NEXT.len() < 1100,
        "{} characters go with every review",
        NEXT.len()
    );
}

#[test]
fn a_render_is_a_change_that_wants_a_look() {
    let mut catalog = ToolCatalog::new();
    register(&mut catalog).unwrap();
    let step = |args: Value| catalog.step("review_3d", &args);
    assert_eq!(step(json!({"file": "a.blend"})), Step::Looked);
    let render = json!({"file": "a.blend", "render": "still"});
    assert_eq!(step(render), Step::Changed);
}

/// A body, a claw on it that flies off at frame 20, and a file made from it that is
/// wider. Needs Blender: `cargo test -p regent-tools --lib -- --ignored a_claw`.
#[tokio::test]
#[ignore = "needs Blender on this computer"]
async fn a_claw_that_comes_off_is_found_and_a_change_is_measured() {
    let (_root, work, ctx) = jailed();
    let make = |file: &str, wide: f32| {
        let path = work.join(file);
        let code = format!(
            "import bpy\n\
             [bpy.data.objects.remove(o) for o in list(bpy.data.objects) if o.type == 'MESH']\n\
             bpy.ops.mesh.primitive_cube_add(size=2)\n\
             bpy.context.object.name = 'body'\n\
             bpy.context.object.scale = ({wide}, 1, 1)\n\
             bpy.ops.mesh.primitive_cone_add(radius1=0.2, depth=0.6, location=(0, 0, 1.2))\n\
             claw = bpy.context.object; claw.name = 'claw'\n\
             claw.keyframe_insert('location', frame=1)\n\
             claw.location.z = 3; claw.keyframe_insert('location', frame=20)\n\
             bpy.context.scene.frame_end = 20\n\
             bpy.ops.wm.save_as_mainfile(filepath={path:?})"
        );
        let blender = find::blender().expect("Blender is here");
        let made = helper(blender)
            .args(["-b", "--factory-startup", "--python-expr", &code])
            .output();
        assert!(made.unwrap().status.success() && path.is_file());
    };
    make("old.blend", 1.0);
    make("new.blend", 1.5);
    let found = ask(json!({"file": "new.blend", "before": "old.blend"}), &ctx).await;
    let off = found["comes_off"].to_string();
    assert!(off.contains("claw") && off.contains("20"), "{found}");
    assert!(!off.contains("frames 1,"), "{found}");
    assert_eq!(found["outline_changed"]["side"], "0%", "{found}");
    assert_ne!(found["outline_changed"]["front"], "0%", "{found}");
    assert!(Path::new(found["picture"].as_str().unwrap()).is_file());
    assert!(ctx.outside().take_picture().is_some());
    assert!(found.get("references").is_none(), "{found}");
}
