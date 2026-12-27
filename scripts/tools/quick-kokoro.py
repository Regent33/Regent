"""Makes the patch that stops Kokoro spending its time on silence.

    pip install onnx onnxruntime numpy
    python scripts/tools/quick-kokoro.py <kokoro-en-v0_19 folder>

Three changes to the model's graph, none to its weights:
1. The last sound of a phrase was held for about 0.55 s and the mark after it
   for 0.2 s, nearly all of it silent. They are capped. The silence before the
   first word stays: without it the model swallows that word. What is cut still
   counts in the model's averages over time, or the voice gets quieter.
2. A 20-sample STFT ran on one core for 14% of the time. The same sums are a
   small convolution. Its lowest bin has no imaginary part, but the sign of the
   rounding error there decides an angle of plus or minus 180 degrees, and the
   voice was 1 to 2 dB quieter and duller (3 to 4 dB per band) with it wrong.
3. The last stage, which turns frames into sound, takes six sevenths of the time
   and as long for silence as for speech: "Paris," was 108 frames, 37 of them
   the word. It now gets the frames with sound and a few silent ones on each
   side, which stand for all the silent ones in its 132 averages over time.
   Leaving the silence out of those changed the voice (6 dB per band); counted,
   it is as before (1 dB, and 0.65 dB between two runs that differ in phase
   alone). The silence goes back as zeros, so the sound keeps its length.

Writes the edits as a list of "copy these bytes, then add these", with the
result's size and SHA-256 for `src/infra/quick_kokoro.rs`.
"""
import hashlib
import struct
import sys
from pathlib import Path

import numpy as np
import onnx
from onnx import helper, numpy_helper

LAST_SOUND = 12.0  # steps of 25 ms
AFTER_IT = 2.0
CLOSING = 2  # silent steps at the very end, which stand for the ones cut
FIRST_LETTER = 17  # token ids below this are marks and the space
SILENT = -4.5  # predicted log energy of a frame; the loudest frame ever left out was -70 dB
BEFORE, AFTER = 2, 4  # frames of 12.5 ms kept around the sound
COUNTED = 3  # silent frames on each side that stand for the rest
FRAME = 300  # samples
# The parts of the last stage at 10 steps a frame; the others have 60, and one more.
COARSE = ("noise_res.0", "resblocks.0", "resblocks.1", "resblocks.2")
# Everything before the last stage that averages over time, and what of it is at 12.5 ms a step.
TIMED = ("/F0.", "/N.", "/decoder/encode", "/decoder/decode")
FINE = ("/F0.1/norm2", "/F0.2", "/N.1/norm2", "/N.2", "/decoder/decode.3/norm2")
OUT = Path(__file__).parents[2] / "src/crates/regent-voice-server/src/infra/kokoro-en-v0_19.patch"


def constant(name, values):
    return helper.make_node("Constant", [], [name], value=numpy_helper.from_array(np.array(values), name))


def cap_the_ending(graph):
    at = next(i for i, node in enumerate(graph.node) if node.name == "/Clip")
    graph.node[at].output[0] = "q_long"
    marked = np.array([LAST_SOUND, AFTER_IT, AFTER_IT], np.float32)
    bare = np.array([1000.0, LAST_SOUND, AFTER_IT], np.float32)
    insert(graph, at + 1, [
        constant("q_last_three", np.array([-3, -2, -1], np.int64)),
        constant("q_axes", np.array([0], np.int64)),
        constant("q_letter", np.array([FIRST_LETTER], np.int64)),
        constant("q_marked", marked),
        constant("q_bare", bare),
        helper.make_node("Squeeze", ["tokens", "q_axes"], ["q_tokens"]),
        helper.make_node("Gather", ["q_tokens", "q_last_three"], ["q_ends"], axis=0),
        helper.make_node("Split", ["q_ends"], ["q_before", "q_end", "q_pad"], axis=0),
        helper.make_node("Less", ["q_end", "q_letter"], ["q_is_mark"]),
        helper.make_node("Where", ["q_is_mark", "q_marked", "q_bare"], ["q_most"]),
        helper.make_node("Gather", ["q_long", "q_last_three"], ["q_held"], axis=0),
        helper.make_node("Min", ["q_held", "q_most"], ["q_capped"]),
        helper.make_node("ScatterElements", ["q_long", "q_last_three", "q_capped"], ["/Clip_output_0"], axis=0),
    ])


def convolve_the_stft(graph):
    made_by = {out: node for node in graph.node for out in node.output}
    at, stft = next((i, node) for i, node in enumerate(graph.node) if node.op_type == "STFT")
    signal, step, window, size = stft.input
    value = lambda name: numpy_helper.to_array(made_by[name].attribute[0].t)
    assert (int(value(step)), int(value(size))) == (5, 20)
    window_values, n = value(window).astype(np.float64), np.arange(20)
    turns = [2 * np.pi * bin_ * n / 20 for bin_ in range(11)]
    turned = [np.sin(t) for t in turns]
    turned[0] = turned[0] + 1e-7  # above zero where the real part is below: +180 degrees, as in training
    filters = [window_values * np.cos(t) for t in turns] + [-window_values * t for t in turned]
    del graph.node[at]
    insert(graph, at, [
        constant("q_wave_shape", np.array([1, 1, -1], np.int64)),
        constant("q_filters", np.stack(filters).astype(np.float32)[:, None, :]),
        constant("q_bins_shape", np.array([1, 2, 11, -1], np.int64)),
        helper.make_node("Reshape", [signal, "q_wave_shape"], ["q_wave"]),
        helper.make_node("Conv", ["q_wave", "q_filters"], ["q_bins"], kernel_shape=[20], strides=[5]),
        helper.make_node("Reshape", ["q_bins", "q_bins_shape"], ["q_parts"]),
        helper.make_node("Transpose", ["q_parts"], [stft.output[0]], perm=[0, 3, 2, 1]),
    ])
    used = {name for node in graph.node for name in node.input}
    for name in {step, window, size} - used:
        graph.node.remove(made_by[name])


def count_what_was_cut(graph):
    at = next(i for i, node in enumerate(graph.node) if "/Clip_output_0" in node.output)
    steps = lambda name, out: [
        helper.make_node("Reshape", [name, "c_flat"], [out + "f"]), helper.make_node("Round", [out + "f"], [out + "r"]),
        helper.make_node("ReduceSum", [out + "r"], [out], keepdims=1),
    ]
    insert(graph, at + 1, [
        constant("c_flat", np.array([-1], np.int64)), constant("c_1", np.array([1], np.int64)),
        constant("c_closing", np.array([CLOSING], np.int64)), constant("c_double", np.array([2], np.float32)),
        *steps("q_long", "c_before"), *steps("/Clip_output_0", "c_after"),
        helper.make_node("Sub", ["c_before", "c_after"], ["c_gone"]),
        helper.make_node("Cast", ["c_after"], ["c_steps"], to=onnx.TensorProto.INT64),
        helper.make_node("Sub", ["c_steps", "c_closing"], ["c_plain"]),
        helper.make_node("ConstantOfShape", ["c_plain"], ["c_w1"], value=numpy_helper.from_array(np.array([1], np.float32))),
        *stands_for("c_gone", "c_w2", CLOSING),
        helper.make_node("Concat", ["c_w1", "c_w2"], ["c_counts"], axis=0),
        helper.make_node("ReduceMean", ["c_counts"], ["c_usual"], keepdims=1),
        helper.make_node("Div", ["c_counts", "c_usual"], ["c_shares"]), helper.make_node("Unsqueeze", ["c_shares", "c_1"], ["c_share"]),
        *each_frame("c_share", 1, "c_25ms"), *each_frame("c_share", 2, "c_12ms"),
        helper.make_node("Mul", ["c_gone", "c_double"], ["c_gone_frames"]),
    ])
    for node in [n for n in graph.node if n.op_type == "ReduceMean" and n.name.startswith(TIMED)]:
        weigh(graph, node, "c_12ms" if node.name.startswith(FINE) else "c_25ms")


def weigh(graph, mean, shares):
    """An average over time counts a silent frame for all it stands for."""
    at = next(i for i, node in enumerate(graph.node) if node.name == mean.name)
    plain, mean.input[0] = mean.input[0], f"w_{at}"
    insert(graph, at, [helper.make_node("Mul", [plain, shares], [f"w_{at}"])])


def skip_the_silence(graph):
    pitch, frames = "/If_output_0", "/decoder/decode.3/Div_output_0"
    last_stage = [node for node in graph.node if node.name.startswith("/decoder/generator")]
    means = [node for node in last_stage if node.op_type == "ReduceMean"]
    for node in last_stage:
        for i, name in enumerate(node.input):
            if name in (pitch, frames):
                node.input[i] = "s_pitch" if name == pitch else "s_frames"
    for node in means:
        weigh(graph, node, "s_10" if node.name.split("/")[3] in COARSE else "s_60")
    one = lambda name, value: constant(name, np.array([value], np.int64))
    ends = max(i for i, node in enumerate(graph.node) if {pitch, frames, "/N_proj/Conv_output_0"} & set(node.output))
    insert(graph, ends + 1, [
        constant("s_silent", np.array(SILENT, np.float32)), one("s_0", 0), one("s_1", 1), one("s_time", -1), one("s_flat", -1),
        one("s_before", BEFORE + COUNTED), one("s_after", AFTER + COUNTED + 1), one("s_counted", COUNTED), one("s_both", 2 * COUNTED), one("s_frame", FRAME),
        helper.make_node("Reshape", ["/N_proj/Conv_output_0", "s_flat"], ["s_energy"]),
        helper.make_node("Greater", ["s_energy", "s_silent"], ["s_sounds"]),
        helper.make_node("Cast", ["s_sounds"], ["s_sound"], to=onnx.TensorProto.INT32),
        helper.make_node("ArgMax", ["s_sound"], ["s_first"], axis=0, keepdims=1),
        helper.make_node("ArgMax", ["s_sound"], ["s_last"], axis=0, keepdims=1, select_last_index=1),
        helper.make_node("Shape", ["s_energy"], ["s_all"]),
        helper.make_node("Sub", ["s_first", "s_before"], ["s_early"]),
        helper.make_node("Max", ["s_early", "s_0"], ["s_from"]),
        helper.make_node("Add", ["s_last", "s_after"], ["s_late"]),
        helper.make_node("Min", ["s_late", "s_all"], ["s_to"]),
        helper.make_node("Sub", ["s_all", "s_to"], ["s_behind"]),
        helper.make_node("Slice", [pitch, "s_from", "s_to", "s_time"], ["s_pitch"]),
        helper.make_node("Slice", [frames, "s_from", "s_to", "s_time"], ["s_frames"]),
        helper.make_node("Sub", ["s_to", "s_from"], ["s_kept"]),
        helper.make_node("Sub", ["s_kept", "s_both"], ["s_plain"]),
        # Each silent frame that stays counts for its share of the ones that go.
        *(helper.make_node("Cast", [name], [name + "_f"], to=onnx.TensorProto.FLOAT) for name in ("s_from", "s_behind")),
        helper.make_node("Add", ["s_behind_f", "c_gone_frames"], ["s_quiet"]),
        *stands_for("s_from_f", "s_w1", COUNTED), *stands_for("s_quiet", "s_w3", COUNTED),
        helper.make_node("ConstantOfShape", ["s_plain"], ["s_w2"], value=numpy_helper.from_array(np.array([1], np.float32))),
        helper.make_node("Concat", ["s_w1", "s_w2", "s_w3"], ["s_counts"], axis=0),
        helper.make_node("ReduceMean", ["s_counts"], ["s_usual"], keepdims=1),
        helper.make_node("Div", ["s_counts", "s_usual"], ["s_shares"]),
        helper.make_node("Unsqueeze", ["s_shares", "s_1"], ["s_share"]),
        *each_frame("s_share", 10, "s_10"), *each_frame("s_share", 60, "s_60x"),
        constant("s_more", np.array([0, 0, 0, 0, 0, 1], np.int64)),
        helper.make_node("Pad", ["s_60x", "s_more"], ["s_60"], mode="edge"),
        helper.make_node("Mul", ["s_from", "s_frame"], ["s_lead"]),
        helper.make_node("Mul", ["s_behind", "s_frame"], ["s_tail"]),
        helper.make_node("Concat", ["s_lead", "s_tail"], ["s_silence"], axis=0),
    ])
    out = next(node for node in graph.node if "audio" in node.output)
    out.output[0] = "s_audio"
    graph.node.append(helper.make_node("Pad", ["s_audio", "s_silence"], ["audio"]))


def stands_for(gone, name, kept):
    """`kept` weights of (gone + kept) / kept."""
    return [
        constant(name + "c", np.array([kept], np.float32)), constant(name + "k", np.array([kept], np.int64)),
        helper.make_node("Add", [gone, name + "c"], [name + "n"]),
        helper.make_node("Div", [name + "n", name + "c"], [name + "d"]),
        helper.make_node("Expand", [name + "d", name + "k"], [name]),
    ]


def each_frame(share, steps, name):
    """The frames' shares, once for each of `steps` finer steps."""
    return [
        constant(name + "n", np.array([1, 1, steps], np.int64)), constant(name + "l", np.array([1, 1, -1], np.int64)),
        helper.make_node("Expand", [share, name + "n"], [name + "e"]),
        helper.make_node("Reshape", [name + "e", name + "l"], [name]),
    ]


def insert(graph, at, nodes):
    for i, node in enumerate(nodes):
        graph.node.insert(at + i, node)


def edits(old, new):
    """[(copy from, length, bytes to add)], found by walking both files."""
    a, b = np.frombuffer(old, np.uint8), np.frombuffer(new, np.uint8)
    out, i, j = [], 0, 0
    while True:
        n = min(len(a) - i, len(b) - j)
        differ = a[i:i + n] != b[j:j + n]
        same = int(differ.argmax()) if differ.any() else n
        start, i, j = i, i + same, j + same
        if j == len(b):
            return [*out, (start, same, b"")]
        for skip in range(4000):
            found = new.find(old[i + skip:i + skip + 64], j, j + 8000)
            if found >= 0:
                break
        else:
            raise SystemExit("the files never line up again")
        out.append((start, same, new[j:found]))
        i, j = i + skip, found


def main():
    source = Path(sys.argv[1]) / "model.onnx"
    old = source.read_bytes()
    model = onnx.load_from_string(old)
    assert model.SerializeToString() == old, "onnx rewrites this file; the edits would not be small"
    cap_the_ending(model.graph)
    count_what_was_cut(model.graph)
    convolve_the_stft(model.graph)
    skip_the_silence(model.graph)
    new = model.SerializeToString()
    steps = edits(old, new)
    assert b"".join(old[at:at + n] + add for at, n, add in steps) == new
    OUT.write_bytes(b"".join(struct.pack("<QQQ", at, n, len(add)) + add for at, n, add in steps))
    print(f"{len(steps)} edits, {OUT.stat().st_size} bytes")
    print("from", len(old), hashlib.sha256(old).hexdigest())
    print("to  ", len(new), hashlib.sha256(new).hexdigest())
    [Path(copy).write_bytes(new) for copy in sys.argv[2:]]


main()
