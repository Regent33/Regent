"""Looks at a saved .blend from all sides, for Regent's `review_3d`. Runs in a Blender of
its own, without a window. It never saves the file.
blender -b --factory-startup -Y file.blend --python review.py -- job.json"""
import json, math, os, re, sys, time
import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

JOB = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf8"))
OUT, TILE, COLUMNS = JOB["out"], 400, 4
SCENE, BEGAN = bpy.context.scene, time.time()
FOUND = {"notes": []}
say = FOUND["notes"].append


def keep():
    with open(os.path.join(OUT, "found.json"), "w", encoding="utf8") as file:
        json.dump(FOUND, file)


def only_volume(obj):
    """Smoke and fire: to the quick view a box, and to the eye nothing with an edge."""
    nodes = [n for s in obj.material_slots if s.material and s.material.node_tree for n in s.material.node_tree.nodes]
    ends = [n for n in nodes if n.type == "OUTPUT_MATERIAL"]
    return bool(ends) and all(n.inputs["Volume"].is_linked and not n.inputs["Surface"].is_linked for n in ends)


def shown():
    """The meshes of the model: what is rendered, without a floor or a backdrop."""
    kinds = ("MESH", "CURVE", "SURFACE", "META", "FONT")
    all_ = [o for o in SCENE.objects if o.type in kinds and not o.hide_render and o.visible_get() and not only_volume(o)]
    sizes = {o.name: max(o.dimensions) for o in all_}
    for big in sorted(all_, key=lambda o: -sizes[o.name])[:6]:
        rest = [o for o in all_ if o is not big]
        if not rest or big.type != "MESH" or len(big.data.polygons) > 600:
            continue
        much = sizes[big.name] / (max(sizes[o.name] for o in rest) or 1)
        # A floor is flat. A bent backdrop or a sky stands around all the rest. The body
        # of a simple model is neither, however big it is beside its claws.
        flat = min(big.dimensions) < 0.03 * sizes[big.name]
        (low, high), others = span([big]), span(rest)
        around = (low <= others[0] + 0.01 * sizes[big.name]).all() and (high >= others[1]).all()
        if much > 1.8 and flat or much > 3 and around:
            all_.remove(big)
    return all_


def span(objects):
    corners = np.array([o.matrix_world @ Vector(c) for o in objects for c in o.bound_box])
    return corners.min(0), corners.max(0)


def islands(mesh):
    """Which loose piece each vertex belongs to, or None for one piece, or far too many."""
    count = len(mesh.vertices)
    if not 0 < count < 150_000 or not mesh.edges:
        return None
    ends = np.empty(len(mesh.edges) * 2, np.int64)
    mesh.edges.foreach_get("vertices", ends)
    a, b, label = ends[::2], ends[1::2], np.arange(count)
    for _ in range(400):
        low = np.minimum(label[a], label[b])
        new = label.copy()
        np.minimum.at(new, a, low)
        np.minimum.at(new, b, low)
        new = new[new]
        if np.array_equal(new, label):
            break
        label = new
    names, label = np.unique(label, return_inverse=True)
    return label if 1 < len(names) <= 60 else None


PIECES = {}


def points(obj, depsgraph, step):
    """Points on the surface of `obj` as it stands now, close enough for `step`."""
    held = obj.evaluated_get(depsgraph)
    mesh = held.to_mesh()
    if mesh is None or not mesh.vertices:
        return None
    count = len(mesh.vertices)
    at = np.empty(count * 3, np.float32)
    mesh.vertices.foreach_get("co", at)
    turn = np.array(held.matrix_world, np.float32)
    at = at.reshape(-1, 3) @ turn[:3, :3].T + turn[:3, 3]
    if PIECES.get(obj.name, (0,))[0] != count:
        PIECES[obj.name] = (count, islands(mesh))
    label = PIECES[obj.name][1]
    label = np.zeros(count, np.int64) if label is None else label
    found, whose = [at], [label]
    mesh.calc_loop_triangles()
    if len(mesh.loop_triangles) < 400_000:
        corners = np.empty(len(mesh.loop_triangles) * 3, np.int64)
        mesh.loop_triangles.foreach_get("vertices", corners)
        a, b, c = (at[corners[i::3]] for i in range(3))
        area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
        many = np.minimum(np.ceil(area / (step * step)), 4000).astype(int)
        if many.sum() < 400_000:
            of = np.repeat(np.arange(len(many)), many)
            u, v = np.random.default_rng(1).random((2, len(of), 1), np.float32)
            u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
            found.append((a[of] + u * (b[of] - a[of]) + v * (c[of] - a[of])).astype(np.float32))
            whose.append(label[corners[0::3][of]])
    held.to_mesh_clear()
    return np.concatenate(found), np.concatenate(whose)


def apart(cloud, whose, names, step):
    """The pieces that touch nothing that leads to the biggest one."""
    cell = np.floor((cloud - cloud.min(0)) / step).astype(np.int64) + 1
    key = cell @ np.array([1, 1 << 20, 1 << 40])
    pair = np.unique(np.stack([key, whose]), axis=1)
    cells, first = np.unique(pair[0], return_index=True)
    last = np.append(first[1:], pair.shape[1]) - 1
    parent = np.arange(len(names))

    def top(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    near = [x + (y << 20) + (z << 40) for x in (-1, 0, 1) for y in (-1, 0, 1) for z in (-1, 0, 1)]
    for shift in near:
        at = np.minimum(np.searchsorted(cells, pair[0] + shift), len(cells) - 1)
        hit = cells[at] == pair[0] + shift
        mine = pair[1][hit]
        for other in (pair[1][first[at[hit]]], pair[1][last[at[hit]]]):
            for a, b in np.unique(np.stack([mine, other]), axis=1).T:
                parent[top(a)] = top(b)
    tops = np.array([top(i) for i in range(len(names))])
    weight = np.bincount(tops[whose], minlength=len(names))
    return {names[i] for i in range(len(names)) if tops[i] != weight.argmax()}


def together(loose):
    """`Cinder 1` to `Cinder 72` are one line, with the frames they share."""
    groups = {}
    for name, frames in loose.items():
        plain = re.sub(r"[\s._·•-]*\d+$", "", re.sub(r" \(piece \d+\)$", "", name))
        groups.setdefault(plain, []).append(frames)
    return [(f"{name} ({len(of)} pieces)" if len(of) > 1 else name, sorted(set().union(*of))) for name, of in groups.items()]


def measure(model, frames):
    size, loose, unseen, boxes = None, {}, [], {}
    for frame in frames:
        if time.time() - BEGAN > 45:
            say(f"Only the frames up to {frame} were measured: the model is heavy.")
            break
        SCENE.frame_set(frame)
        depsgraph = bpy.context.evaluated_depsgraph_get()
        if size is None:
            corners = np.array([o.matrix_world @ Vector(c) for o in model for c in o.bound_box])
            size = float(np.linalg.norm(np.ptp(corners, axis=0))) or 1.0
        clouds, whose, names = [], [], []
        for obj in model:
            got = points(obj, depsgraph, size * 0.012)
            if got is None:
                continue
            many = int(got[1].max()) + 1
            clouds.append(got[0])
            whose.append(got[1] + len(names))
            names += [obj.name] if many == 1 else [f"{obj.name} (piece {i + 1})" for i in range(many)]
        cloud = np.concatenate(clouds)
        boxes[frame] = (cloud.min(0).tolist(), cloud.max(0).tolist())
        for name in apart(cloud, np.concatenate(whose), names, size * 0.012):
            loose.setdefault(name, []).append(frame)
        if SCENE.camera:
            some = cloud[:: max(1, len(cloud) // 400)]
            seen = [world_to_camera_view(SCENE, SCENE.camera, Vector(p)) for p in some]
            share = sum(0 <= p.x <= 1 and 0 <= p.y <= 1 and p.z > 0 for p in seen) / len(seen)
            if share < 0.7:
                unseen.append(f"frame {frame}: {share:.0%} of it in the picture")
    done = [f for f in frames if f <= frame]
    FOUND["size"] = [round(b - a, 3) for a, b in zip(*boxes[frames[0]])]
    sometimes = {n: f for n, f in loose.items() if len(f) < len(done)}
    FOUND["comes_off"] = [f"{n}: away from the rest at frames {f}" for n, f in together(sometimes)][:15]
    FOUND["never_touches"] = [n for n, _ in together({n: f for n, f in loose.items() if n not in sometimes})][:15]
    FOUND["camera_misses"] = unseen
    return boxes


def look_at(camera, box, way):
    """From `way`, so near that the whole box just fits."""
    middle, size = Vector([(a + b) / 2 for a, b in zip(*box)]), math.dist(*box)
    turn = Vector(way).normalized().to_track_quat("Z", "Y")
    corners = [turn.inverted() @ (Vector((x, y, z)) - middle) for x in (box[0][0], box[1][0]) for y in (box[0][1], box[1][1]) for z in (box[0][2], box[1][2])]
    camera.data.type, camera.data.clip_end = "ORTHO", size * 20
    camera.data.ortho_scale = 2.1 * max(max(abs(c.x), abs(c.y)) for c in corners)
    camera.location = middle + turn @ Vector((0, 0, size * 3))
    camera.rotation_euler = turn.to_euler()


def picture(name, label, tile=TILE):
    render = SCENE.render
    render.resolution_x, render.resolution_y, render.resolution_percentage = tile, tile, 100
    render.use_stamp_note, render.stamp_note_text = True, label
    render.filepath = os.path.join(OUT, name + ".png")
    bpy.ops.render.render(write_still=True)
    return pixels(render.filepath, tile)


def pixels(path, tile):
    image = bpy.data.images.load(path)
    width, height = image.size
    raw = np.empty(width * height * 4, np.float32)
    image.pixels.foreach_get(raw)
    raw = raw.reshape(height, width, 4)
    scale = max(width, height) / tile
    high, wide = max(1, int(height / scale)), max(1, int(width / scale))
    rows, columns = (np.arange(high) * scale).astype(int), (np.arange(wide) * scale).astype(int)
    square = np.zeros((tile, tile, 4), np.float32)
    seen = raw[rows][:, columns]
    # What is see-through stands on a light grey: a dark model got lost on black.
    seen[..., :3] = seen[..., :3] * seen[..., 3:] + 0.62 * (1 - seen[..., 3:])
    square[(tile - high) // 2:][:high, (tile - wide) // 2:][:, :wide] = seen
    square[..., 3] = 1
    bpy.data.images.remove(image)
    return square


def sheet(tiles):
    rows = math.ceil(len(tiles) / COLUMNS)
    whole = np.zeros((rows * TILE, COLUMNS * TILE, 4), np.float32)
    whole[..., 3] = 1
    for i, (_, tile) in enumerate(tiles):
        row, column = rows - 1 - i // COLUMNS, i % COLUMNS
        whole[row * TILE:][:TILE, column * TILE:][:, :TILE] = tile
    image = bpy.data.images.new("sheet", COLUMNS * TILE, rows * TILE)
    image.pixels.foreach_set(whole.ravel())
    image.filepath_raw, image.file_format = os.path.join(OUT, "sheet.jpg"), "JPEG"
    image.save()
    bpy.data.images.remove(image)
    FOUND["pictures"] = [label for label, _ in tiles]
    keep()


exec(compile(open(JOB["looks"], encoding="utf8").read(), "looks.py", "exec"))
