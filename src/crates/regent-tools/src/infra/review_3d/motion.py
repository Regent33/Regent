# An animated scene in numbers, from every frame of it.
AXES = ("+X", "-X", "+Y", "-Y", "+Z", "-Z")


def follow(model, first, last):
    """Where everything stands at every frame: its middle, its box, its turn, its lowest
    points, and what the camera sees. Bones too: an arm that flips moves no object."""
    above = {up for o in model for up in ancestors(o)}
    watched, rigs = [*model, *(above - set(model))], [o for o in above | set(model) if o.type == "ARMATURE"]
    bones = [(rig, bone) for rig in rigs for bone in rig.pose.bones][:300]
    track = {"objects": watched, "bones": bones, "box": [], "turn": [], "low": [], "tail": [], "gone": [], "see": []}
    simple, began = (SCENE.render.use_simplify, SCENE.render.simplify_subdivision), time.time()
    SCENE.render.use_simplify, SCENE.render.simplify_subdivision = True, 0  # where it goes, not how round it is
    for frame in range(first, last + 1):
        if late(25, began):
            say(f"Its motion was measured up to frame {frame - 1}: the scene is heavy.")
            break
        SCENE.frame_set(frame)
        depsgraph = bpy.context.evaluated_depsgraph_get()
        turns, boxes, lows = [], [], []
        for obj in watched:
            held = obj.evaluated_get(depsgraph)
            turn = np.array(held.matrix_world)
            box = np.array([tuple(c) for c in held.bound_box]) if obj.type in KINDS else np.zeros((8, 3))
            at = box
            if obj.type == "MESH" and obj in model and len(held.data.vertices):
                raw = np.empty(len(held.data.vertices) * 3, np.float32)
                held.data.vertices.foreach_get("co", raw)
                at = raw.reshape(-1, 3)
            high = at @ turn[2, :3]
            at = at[np.argpartition(high, 15)[:16]] if len(at) > 16 else at[np.arange(16) % len(at)]
            turns.append(np.array(held.matrix_world @ root(obj)))
            boxes.append(box @ turn[:3, :3].T + turn[:3, 3])
            lows.append(at @ turn[:3, :3].T + turn[:3, 3])
        track["turn"].append(turns)
        track["box"].append(boxes)
        track["low"].append(lows)
        track["gone"].append([o.hide_render or abs(np.linalg.det(t[:3, :3])) < 1e-12 for o, t in zip(watched, turns)])
        track["tail"].append([rig.matrix_world @ rig.pose.bones[bone.name].tail for rig, bone in bones])
        if SCENE.camera:
            eye, render = SCENE.camera.evaluated_get(depsgraph), SCENE.render
            lens = eye.calc_matrix_camera(depsgraph, x=render.resolution_x, y=render.resolution_y, scale_x=render.pixel_aspect_x, scale_y=render.pixel_aspect_y)
            track["see"].append(np.array(lens @ eye.matrix_world.inverted()))
    SCENE.render.use_simplify, SCENE.render.simplify_subdivision = simple
    return {k: np.array(v) if k not in ("objects", "bones") else v for k, v in track.items()}


def root(obj):
    """What the first bone of a rig adds: many rigs walk while their object stands still."""
    first = next((b for b in obj.pose.bones if not b.parent), None) if obj.type == "ARMATURE" else None
    return first.matrix @ first.bone.matrix_local.inverted() if first else Matrix()


def ancestors(obj):
    while obj.parent:
        obj = obj.parent
        yield obj


def leaps(path, size, gone):
    """The steps that are far bigger than the ones around them: [(index, how far)]. A start, a stop
    and a bounce aren't any. Nobody sees a leap while it is hidden."""
    step = np.linalg.norm(np.diff(path, axis=0), axis=1)
    found, around = [], np.concatenate([[0, 0], step, [0, 0]])
    for t, far in enumerate(step):
        if far < 0.05 * size or gone[t] or gone[t + 1]:
            continue
        back = t + 2 < len(path) and np.linalg.norm(path[t + 2] - path[t]) < 0.5 * far
        if far > 4 * max(around[t + 1], around[t + 3]) or back and far > 4 * max(around[t + 1], around[t + 4]):
            found.append((t, float(far)))
    return found


def spins(turn, gone):
    """The same for a turn: [(index, degrees)]."""
    plain = turn[:, :3, :3] / np.maximum(np.linalg.norm(turn[:, :3, :3], axis=1, keepdims=True), 1e-9)
    same = np.einsum("tij,tij->t", plain[1:], plain[:-1])
    step = np.concatenate([[0], np.degrees(np.arccos(np.clip((same - 1) / 2, -1, 1))), [0]])
    return [(t - 1, float(step[t])) for t in range(1, len(step) - 1)
            if step[t] > 40 and step[t] > 4 * max(step[t - 1], step[t + 1]) and not (gone[t - 1] or gone[t])]


def heading(path, turn):
    """Which of its own sides goes first, and how far it turns away from that: (side, mean, worst, index)."""
    way = np.gradient(path, axis=0)
    speed = np.linalg.norm(way, axis=1)
    quick = np.flatnonzero(speed > 0.2 * speed.max())
    plain = turn[:, :3, :3] / np.maximum(np.linalg.norm(turn[:, :3, :3], axis=1, keepdims=True), 1e-9)
    own = np.einsum("tji,tj->ti", plain[quick], way[quick] / speed[quick, None])
    mean = own.mean(0)
    side = int(abs(mean).argmax())
    off = np.degrees(np.arccos(np.clip(own[:, side] * np.sign(mean[side]), -1, 1)))
    return AXES[2 * side + int(mean[side] < 0)], float(off.mean()), float(off.max()), int(quick[off.argmax()])


def moving(track, size):
    """What moves, each thing once: a plane and not its twelve parts. {leader: its members}"""
    where = {o: i for i, o in enumerate(track["objects"])}
    moves = {o for o, i in where.items() if max(np.ptp(track["box"][:, i], axis=0).max() / size, np.ptp(track["turn"][:, i, :3, :3], axis=0).max()) > 0.005}
    moves |= {rig for i, (rig, _) in enumerate(track["bones"]) if np.ptp(track["tail"][:, i], axis=0).max() > 0.005 * size}
    groups = {}
    for obj, i in where.items():
        if obj in moves and obj.type in KINDS:
            leader = next((up for up in reversed(list(ancestors(obj))) if up in moves), obj)
            groups.setdefault(leader, []).append(i)
    return groups
