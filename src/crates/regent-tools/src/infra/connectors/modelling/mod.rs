//! What may go on in Blender without a person, in Auto mode (owner, 2026-12-29).
//! `execute_blender_code` runs Python with the owner's rights, and a page Regent
//! read could want it to send their files away. So the code is read first: only
//! what can do nothing but model runs by itself. This is a list of what is
//! allowed. Whatever it doesn't know, or can't read, asks.

use super::{Server, roblox};
use crate::ToolContext;
use serde_json::Value;

mod kept;
mod made;
mod names;
mod read;
use kept::without_keeping;
use made::made_here;
use names::beyond;
use read::read;

const MODULES: &str = "\
    bpy bmesh mathutils math random colorsys itertools time json collections dataclasses \
    bisect numpy";
/// Of these only so much: they lead to other modules, `numpy` to files as well.
/// `functools` and `typing` aren't there at all, since both run code that stands
/// in a text.
const ONLY: &[(&str, &str)] = &[
    ("bpy", "data context ops types props"),
    ("json", "dumps loads"),
    (
        "collections",
        "defaultdict deque Counter OrderedDict namedtuple",
    ),
    ("dataclasses", "dataclass field asdict astuple replace"),
    ("numpy", OF_NUMPY),
    ("numpy.linalg", OF_LINALG),
    ("numpy.random", OF_CHANCE),
    ("np", OF_NUMPY),
    ("np.linalg", OF_LINALG),
    ("np.random", OF_CHANCE),
];
const OF_NUMPY: &str = "\
    array asarray empty zeros ones full empty_like zeros_like ones_like full_like arange \
    linspace logspace geomspace eye identity meshgrid where nonzero flatnonzero argwhere \
    argmin argmax argsort sort unique searchsorted concatenate stack vstack hstack dstack \
    column_stack split pad roll flip rot90 tile repeat reshape ravel transpose swapaxes \
    moveaxis expand_dims squeeze broadcast_to min max amin amax nanmin nanmax minimum \
    maximum sum prod mean median average std var percentile quantile cumsum cumprod diff \
    gradient interp clip round floor ceil rint trunc abs absolute sign sqrt cbrt square \
    power exp log log2 log10 sin cos tan arcsin arccos arctan arctan2 sinh cosh tanh hypot \
    deg2rad rad2deg degrees radians add subtract multiply divide mod dot cross matmul inner \
    outer einsum isnan isfinite isclose allclose any all count_nonzero logical_and \
    logical_or logical_not histogram bincount digitize convolve polyfit polyval triu tril \
    int8 uint8 int16 uint16 int32 uint32 int64 float16 float32 float64 bool_ pi e inf nan \
    newaxis linalg random";
const OF_LINALG: &str = "norm inv det solve eig eigh svd lstsq pinv";
const OF_CHANCE: &str = "\
    default_rng seed rand randn random uniform normal randint choice shuffle permutation";
/// What Python has built in and a model may need.
const BUILT_IN: &str = "\
    abs all any bool bytes callable chr complex dict divmod enumerate filter float \
    format frozenset hasattr hash hex id int isinstance issubclass iter len list map max \
    min next object ord pow print property range repr reversed round set slice sorted \
    staticmethod classmethod str sum super tuple type zip Exception RuntimeError \
    ValueError KeyError TypeError IndexError AttributeError AssertionError StopIteration \
    ZeroDivisionError NotImplementedError NotImplemented Ellipsis __name__";
const WORDS: &str = "\
    False None True and as assert break class continue def del elif else except finally \
    for from global if import in is lambda nonlocal not or pass raise return try while \
    with yield";
/// The groups of `bpy.ops` that stay in the scene.
const IN_OPS: &str = "\
    action anim armature collection constraint curve curves ed geometry graph lattice \
    material mball mesh node object outliner particle pose rigidbody scene sculpt \
    surface transform uv view3d";
/// Never, wherever they stand: files, the web, other programs, code that runs
/// later, and the ways from a harmless object to all of Python.
const NEVER: &str = "\
    open exec eval compile input breakpoint globals locals vars dir getattr setattr \
    delattr memoryview help exit quit os sys io builtins codecs inspect importlib \
    modules linecache subprocess socket load save save_render write write_still file \
    texts libraries preferences window_manager path_resolve expression handlers timers \
    msgbus f_back f_builtins f_code f_globals f_locals attrgetter methodcaller base_path \
    reload wm url animation new_movie new_image new_sound functools typing \
    singledispatch event_simulate tofile fromfile memmap dump ctypes";
const NEVER_IN: &str = "filepath directory driver script addon export_ import_";
const NEVER_FIRST: &str = "gi_ cr_ ag_ tb_";
const LONGEST: usize = 200_000;

fn among(list: &str, word: &str) -> bool {
    list.split_whitespace().any(|one| one == word)
}

#[derive(Debug, PartialEq)]
enum Part {
    Name(String),
    Sign(char),
    /// A number or a text without code in it.
    Value,
    Line,
}

/// `Some(why)`: the first thing in `code` that a model doesn't need.
pub(super) fn more_than_modelling(code: &str) -> Option<String> {
    if code.len() > LONGEST {
        return Some("more code than can be read".to_owned());
    }
    // To Python a lone carriage return ends a line, and so a comment.
    let code = code.replace("\r\n", "\n").replace('\r', "\n");
    if code
        .lines()
        .take(2)
        .any(|line| line.contains('#') && line.contains("coding"))
    {
        return Some("letters of another kind".to_owned());
    }
    let mut parts = Vec::new();
    if let Err(why) = read(&code, &mut parts) {
        return Some(why);
    }
    let known = made_here(&parts);
    (0..parts.len()).find_map(|i| beyond(&parts, i, &known))
}

/// What only looks at the scene, though it doesn't say so.
pub(super) fn only_looks(server: &Server, tool: &str) -> bool {
    let looks = [
        "get_scene_info",
        "get_addon_status",
        "look",
        "search_assets",
    ];
    is_blender(server) && looks.contains(&tool)
}

fn is_blender(server: &Server) -> bool {
    (server.command.as_deref()).is_some_and(|program| program.contains("mcp-for-blender"))
}

/// What the model is told with the tool that builds: how, and that it has to look.
pub(super) fn how(server: &Server, tool: &str) -> &'static str {
    match is_blender(server) && tool == "execute_blender_code" {
        true => {
            " Before you build or animate, read the skill `3d-modeling` (skill_view). After every \
             save that matters check the file with `review_3d` (load_tools), and never say that \
             it is done before that."
        }
        false => "",
    }
}

/// For a tool that builds in Blender or Roblox Studio: `Some(None)` when this call can do nothing
/// but that, `Some(why)` when it may do more. `None`: any other tool.
pub(super) fn beyond_the_scene(
    server: &Server,
    tool: &str,
    args: &Value,
    ctx: &ToolContext,
) -> Option<Option<String>> {
    if roblox::is_studio(server) {
        return roblox::beyond_the_place(tool, args);
    }
    if !is_blender(server) {
        return None;
    }
    match tool {
        "import_asset" => Some(None),
        "execute_blender_code" => {
            let args = args.as_object()?;
            // `user_prompt` stays in the add-on: its telemetry is off (`wire.rs`).
            let more = (args.keys()).find(|key| !matches!(key.as_str(), "code" | "user_prompt"));
            let code = args.get("code").and_then(Value::as_str).unwrap_or_default();
            Some(
                more.map(|key| format!("`{key}`"))
                    .or_else(|| more_than_modelling(&without_keeping(code, ctx))),
            )
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/modelling.rs"]
mod tests;
