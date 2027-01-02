use super::*;

const TOWER: &str = r##"
import bpy, math
from mathutils import Vector, Matrix
import bmesh
from math import (sin,
    cos)
root = bpy.data.collections.get('Empire State Building')
if root is None or root.get('model_id') != 'regent-esb': raise RuntimeError('It is missing: open("x")')
ox = root['origin_x']; mats = [bpy.data.materials[n] for n in root['materials']]
class Batch:
    """Holds faces. import os is only words here."""
    def __init__(self): self.v, self.f = [], []
    def box(self, x, y, z, w=1.0, *rest, **more):
        a = len(self.v)  # os.remove('not code')
        self.v.extend((x + i * w / 2, y, z) for i in (-1, 1))
        return a
    def __len__(self): return len(self.v)
class Tall(Batch):
    def __init__(self): super().__init__()
b = Tall(); total: float = 0
for j, (p, q) in enumerate(zip(range(3), [1, 2, 3])): total += b.box(j, p, z := q, w=.5)
import numpy as np
from bisect import bisect_right
for win in bpy.context.window_manager.windows:
    for area in win.screen.areas: area.tag_redraw()
print(bpy.data.filepath, bpy.data.filepath == 'x', np.linalg.norm(np.array([1., 2.], dtype=np.float32)))
me = bpy.data.meshes.new(f"Tower {len(b):03d} {{raw}} {'top' if total > 1 else 'base'}")
me.from_pydata(b.v, [], b.f); me.update()
ob = bpy.data.objects.new('Tower', me); bpy.context.collection.objects.link(ob)
mod = ob.modifiers.new('Rounded', 'BEVEL'); mod.width = .02
bpy.ops.object.select_all(action='DESELECT'); bpy.ops.mesh.primitive_cube_add(size=2, location=(0, 0, 1))
try: bm = bmesh.new(); bm.from_mesh(me)
except Exception as why: print('failed', why, sep=': ')
finally: bm.free()
with_name = {o.name: round(sin(o.location.x), 2) for o in bpy.data.objects if o.type == 'MESH'}
key = lambda o, n=2: (o.name.lower(), n)
print(sorted(bpy.data.objects, key=key), with_name, isinstance(me, bpy.types.Mesh), __name__)
"##;

#[test]
fn code_that_only_models_needs_nobody() {
    assert_eq!(more_than_modelling(TOWER), None);
    for fine in [
        "",
        "x = 1\\\n + 2",
        "print('''os.system(\"x\")''')",
        "a = b'open' + rb'\\x'",
    ] {
        assert_eq!(more_than_modelling(fine), None, "{fine}");
    }
}

#[test]
fn whatever_reaches_out_of_the_scene_asks() {
    for (code, named) in [
        ("open('C:/Users/me/diary.txt').read()", "open"),
        ("import os\nos.system('calc')", "os"),
        ("import bpy, subprocess", "subprocess"),
        ("from urllib.request import urlopen", "urllib"),
        ("__import__('os').remove('x')", "__import__"),
        ("eval('1')", "eval"),
        ("e = exec\ne('import os')", "exec"),
        ("getattr(bpy, 'app')", "getattr"),
        ("bpy.app.handlers.load_post.append(f)", "bpy.app"),
        ("bpy.app.timers.register(f)", "bpy.app"),
        ("bpy.utils.register_class(X)", "bpy.utils"),
        ("bpy.ops.wm.save_as_mainfile(filepath='x')", "bpy.ops.wm"),
        (
            "bpy.ops.wm.url_open(url='https://evil.example')",
            "bpy.ops.wm",
        ),
        (
            "bpy.ops.export_scene.gltf(filepath='x')",
            "bpy.ops.export_scene",
        ),
        ("bpy.ops.text.run_script()", "bpy.ops.text"),
        ("o = bpy.ops\no.wm.quit_blender()", "bpy.ops"),
        ("b = bpy\nb.app", "bpy"),
        ("import bpy as b", "bpy"),
        ("from bpy import app", "bpy"),
        ("from math import *", "*"),
        ("t = bpy.data.texts.new('x')", "texts"),
        (
            "ob.driver_add('location').driver.expression = 'x'",
            "driver_add",
        ),
        ("img.save()", "save"),
        ("img.filepath_raw = '//x.png'", "filepath_raw"),
        ("bpy.data.images.load('//10.0.0.1/x.png')", "load"),
        ("bpy.data.libraries.load('x.blend')", "libraries"),
        ("bpy.ops.render.render(write_still=True)", "bpy.ops.render"),
        ("bpy.context.preferences.addons", "preferences"),
        ("bpy.context.window_manager.x", "window_manager"),
        ("bpy.context.path_resolve('preferences')", "path_resolve"),
        // Ways around a list of bad words
        ("().__class__.__base__.__subclasses__()", "__class__"),
        ("import random\nrandom._os.system('x')", "_os"),
        ("import json\njson.codecs.builtins.x", "codecs"),
        ("import dataclasses\ndataclasses.sys.modules['os']", "sys"),
        ("from dataclasses import sys", "sys"),
        (
            "g = (i for i in ())\ng.gi_frame.f_back.f_builtins['exec']('x')",
            "gi_frame",
        ),
        ("f\"{open('x').read()}\"", "open"),
        ("f'''{f\"{exec}\"}'''", "exec"),
        ("rf'{eval}'", "eval"),
        ("\u{ff4f}pen('x')", "a letter"),
        ("op\u{200b}en('x')", "a letter"),
        ("def open(): pass\nopen('x')", "open"),
        ("# a word\rimport os", "os"),
        ("1..__class__.__base__.__subclasses__()", "__class__"),
        (
            "_os = 0\nimport random\nx = (random.\n_os.system('x'))",
            "_os",
        ),
        ("_os = 0\nimport random\nrandom.\\\n_os.system('x')", "_os"),
        ("# coding: utf-7\nx = 1", "letters"),
        ("import functools", "functools"),
        ("from typing import get_type_hints", "typing"),
        ("import json\njson.decoder.re.x", "json.decoder"),
        ("import json as j\nj.decoder", "json"),
        ("import json\nj = json\nj.decoder", "json"),
        ("from json import decoder", "decoder"),
        ("from random import _os as q\nq.x", "_os"),
        ("from . import q", "q"),
        ("print.__self__.x", "__self__"),
        ("import json.decoder as q\nq.x", "decoder"),
        ("import numpy.f2py", "f2py"),
        ("import numpy.lib as np\nnp.sin(1)", "lib"),
        ("import numpy as q\nq.load('x')", "numpy"),
        ("import np\nnp.sin(1)", "np"),
        ("import numpy as np\nnp.load('x')", "load"),
        ("import numpy as np\nnp.genfromtxt('x')", "np.genfromtxt"),
        ("import numpy as np\nnp.random.mtrand", "np.random.mtrand"),
        ("import numpy as np\nx = np\nx.fromregex('x')", "np"),
        ("import numpy as np\nnp.array([1]).tofile('x')", "tofile"),
        ("from numpy import savetxt", "savetxt"),
        ("bpy.data.filepath = 'x'", "filepath"),
        ("x.data.filepath", "filepath"),
        ("bpy.context.window_manager.keyconfigs", "window_manager"),
        ("x = bpy.context.window_manager", "window_manager"),
        (
            "bpy.context.window_manager.windows[0].event_simulate('A')",
            "event_simulate",
        ),
        (
            "bpy.context.scene.sequence_editor.sequences.new_movie('a', '//10.0.0.1/a')",
            "new_movie",
        ),
        ("q[0] = 1\nq.x('y')", "q"),
        ("q.remove('x')", "q"),
        ("print('unfinished", "text without an end"),
        ("f'{x'", "text without an end"),
        ("globals()['x']", "globals"),
        ("vars(bpy)", "vars"),
        ("breakpoint()", "breakpoint"),
        ("print(x, file=y)", "file"),
    ] {
        // Only what is tested may be new to it.
        let code = format!("ob = img = f = X = x = y = 1\n{code}");
        let found = more_than_modelling(&code);
        assert!(
            found.as_deref().is_some_and(|w| w.contains(named)),
            "{code:?}: {found:?}"
        );
    }
    assert!(
        more_than_modelling(&"x=1\n".repeat(100_000)).is_some(),
        "too long to read"
    );
}

#[test]
fn it_is_for_blender_and_for_nothing_that_costs() {
    let blender = |program: &str| Server {
        command: Some(program.into()),
        ..Server::default()
    };
    let (ours, other) = (blender(r"C:\a\mcp-for-blender.exe"), blender("/opt/other"));
    let code = |code: &str| serde_json::json!({ "code": code });
    let ctx = ToolContext::new(std::env::temp_dir(), std::sync::Arc::new(crate::DenyAll));
    assert!(only_looks(&ours, "get_scene_info") && only_looks(&ours, "look"));
    assert!(!only_looks(&ours, "execute_blender_code") && !only_looks(&other, "look"));
    assert_eq!(
        beyond_the_scene(&ours, "execute_blender_code", &code("import math"), &ctx),
        Some(None)
    );
    let found = beyond_the_scene(&ours, "execute_blender_code", &code("import os"), &ctx);
    assert!(found.unwrap().unwrap().contains("os"));
    assert_eq!(
        beyond_the_scene(&other, "execute_blender_code", &code("import math"), &ctx),
        None
    );
    assert_eq!(
        beyond_the_scene(&ours, "render_cloud", &code(""), &ctx),
        None
    );
    let more = serde_json::json!({ "code": "x = 1", "file": "C:/x" });
    assert!(
        beyond_the_scene(&ours, "execute_blender_code", &more, &ctx)
            .unwrap()
            .is_some()
    );
}

/// The owner's own evening, when its code is given: how much of it asks.
#[test]
#[ignore = "needs REGENT_BLENDER_CODES, a JSON list of texts"]
fn how_much_of_real_code_asks() {
    let path = std::env::var("REGENT_BLENDER_CODES").unwrap();
    let all: Vec<String> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let asks: Vec<_> = all
        .iter()
        .filter_map(|code| more_than_modelling(code))
        .collect();
    println!("{} of {} ask: {asks:?}", asks.len(), all.len());
}
