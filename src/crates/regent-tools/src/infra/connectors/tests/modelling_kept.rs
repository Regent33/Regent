use super::super::more_than_modelling;
use super::*;

/// A job that had looked at its own model couldn't save it with nobody there.
#[test]
fn keeping_the_model_in_the_project_needs_nobody() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("there.blend"), "mine").unwrap();
    std::fs::write(dir.path().join("there.png"), "mine").unwrap();
    let ctx = crate::ToolContext::new(
        std::fs::canonicalize(dir.path()).unwrap(),
        std::sync::Arc::new(crate::DenyAll),
    );
    let here = dir.path().display().to_string();
    let asks = |code: &str| more_than_modelling(&without_keeping(code, &ctx));
    let twice = here.replace('\\', "\\\\");
    for fine in [
        format!(
            "import bpy\nbpy.ops.wm.save_as_mainfile(filepath=r\"{here}/pot_v1.blend\", copy=True)"
        ),
        format!("bpy.ops.wm.save_as_mainfile(filepath='{twice}/pot_v2.blend')"),
        format!(
            "s = bpy.context.scene\ns.render.filepath = r'{here}/pot.png'\nbpy.ops.render.render(write_still=True)"
        ),
        format!(
            "bpy.context.scene.render.filepath = r\"{here}/frames/f_\"\nif True:\n    bpy.ops.render.render(animation=True)"
        ),
    ] {
        assert_eq!(asks(&fine), None, "{fine}");
    }
    let (s, render) = (
        "s = bpy.context.scene\n",
        "bpy.ops.render.render(write_still=True)",
    );
    let other = std::env::temp_dir().display().to_string();
    for bad in [
        // Somewhere else, or over something that is there.
        format!("bpy.ops.wm.save_as_mainfile(filepath=r\"{other}/x.blend\")"),
        format!("bpy.ops.wm.save_as_mainfile(filepath=r\"{here}/../x.blend\")"),
        format!("bpy.ops.wm.save_as_mainfile(filepath=r\"{here}/there.blend\")"),
        r#"bpy.ops.wm.save_as_mainfile(filepath="//x.blend")"#.to_owned(),
        r#"bpy.ops.wm.save_as_mainfile(filepath="x.blend")"#.to_owned(),
        r#"bpy.ops.wm.save_as_mainfile(filepath=r"\\server\x\x.blend")"#.to_owned(),
        "bpy.ops.wm.save_mainfile()".to_owned(),
        // Another kind of file, or a path that is worked out.
        format!("bpy.ops.wm.save_as_mainfile(filepath=r\"{here}/x.py\")"),
        format!("bpy.ops.wm.save_as_mainfile(filepath=f\"{here}/x.blend\")"),
        format!("bpy.ops.wm.save_as_mainfile(filepath=r\"{here}/x.blend\"); open('x')"),
        format!("bpy.ops.wm.save_as_mainfile(filepath=r\"{here}/x.blend\", copy=evil())"),
        // A render goes where the last line before it said.
        "bpy.ops.render.render(write_still=True)".to_owned(),
        format!(
            "{s}s.render.filepath = r'{here}/there.png'\nbpy.ops.render.render(write_still=True)"
        ),
        format!(
            "{s}s.render.filepath = r'{here}/a.png'\ns.render.filepath = r'{other}/a.png'\nbpy.ops.render.render(write_still=True)"
        ),
        // Another scene than the one that renders.
        format!("s = bpy.data.scenes[1]\ns.render.filepath = r'{here}/a.png'\n{render}"),
        format!("{s}s = bpy.data.scenes[1]\ns.render.filepath = r'{here}/a.png'\n{render}"),
        format!("{s}s.render.filepath = r'{here}/a.bat'\nbpy.ops.render.render(write_still=True)"),
        format!("x[0].render.filepath = r'{here}/a.png'"),
    ] {
        assert!(asks(&bad).is_some(), "{bad}");
    }
}
