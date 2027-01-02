# What the motion looks like: speed, leaps, where its nose points, what it flies through.


def under(part, points, reach):
    """How deep the deepest of `points` is below a flat top of `part`, or 0."""
    over_it = (points[:, :2] >= part.low[:2]).all(1) & (points[:, :2] <= part.high[:2]).all(1)
    deep = 0.0
    for p in points[over_it & (points[:, 2] < part.high[2]) & (points[:, 2] > part.low[2] - reach)]:
        if not part.closed or within(part, p):
            hit = part.tree.ray_cast(Vector(p), UP, reach)
            if hit[0] is not None and abs(hit[1].z) > 0.95:
                deep = max(deep, hit[3])
    return deep


def ground_below(still, p):
    """(how far, what) straight below `p`."""
    hits = [(hit[3], part.name) for part in still if (hit := part.tree.ray_cast(Vector(p) + UP * 1e-4, -UP))[0] is not None]
    return min(hits, default=(math.inf, None))


def crashes(name, path, low, size, still, first, gone):
    """Where it goes into something that stands still, or through it."""
    for part in still:
        if see_through(part.obj):
            continue
        deep = [0.0 if hid else under(part, points, size) for points, hid in zip(low, gone)]
        # As deep as it was at the start is a joint, or `cuts` has said it.
        frames = [first + t for t, d in enumerate(deep) if d > deep[0] + 0.02 * size]
        if frames:
            fault(1, f"{name} goes {long(max(deep))} into {part.name} at frames {over(frames)}")
            yield part.name
            continue
        for t, (a, b) in enumerate(zip(path, path[1:])):
            way = Vector(b - a)
            if way.length > 1e-6 and not gone[t] and part.tree.ray_cast(Vector(a), way, way.length)[0] is not None:
                fault(1, f"{name} passes through {part.name} between frames {first + t} and {first + t + 1}")
                break


def jumpy(name, path, turn, size, first, gone, before=()):
    """Says where it jumps or flips, and gives the steps back, so that its parts aren't named too."""
    far, flips = ([(t, much) for t, much in found if t not in before] for found in (leaps(path, size, gone), spins(turn, gone) if turn is not None else []))
    if far:
        fault(1, f"{name} jumps {long(max(m for _, m in far))} at frames {over({first + t + 1 for t, _ in far})}")
    elif flips:
        fault(2, f"{name} turns {max(m for _, m in flips):.0f} degrees in one frame, at frames {over({first + t + 1 for t, _ in flips})}")
    return {t for t, _ in far + flips} | set(before)


def in_picture(see, boxes, name, first):
    """How big it is for the camera, and when it leaves the picture."""
    size, seen = [], []
    for lens, box in zip(see, boxes):
        at = np.concatenate([box, np.ones((len(box), 1))], 1) @ lens.T
        at = at[at[:, 3] > 1e-6]
        if not len(at):
            size.append(0.0)
            seen.append(0.0)
            continue
        flat = at[:, :2] / at[:, 3:] / 2 + 0.5
        low, high = flat.min(0), flat.max(0)
        part = np.maximum(0, np.minimum(high, 1) - np.maximum(low, 0)) / np.maximum(high - low, 1e-6)
        size.append(float((high - low).max()))
        seen.append(float(part.prod()))
    lost = [first + t for t, share in enumerate(seen) if share < 0.7]
    if lost:
        FOUND["camera_misses"] = [f"{name} leaves the picture at frames {over(lost)}, at worst {min(seen):.0%} of it is left"]
    small, big = int(np.argmin(size)), int(np.argmax(size))
    return f"takes up {size[small]:.0%} (frame {first + small}) to {size[big]:.0%} (frame {first + big}) of the picture"


def course(model, floor, size, first, last):
    """Says how everything moves. Gives the paths for the picture, and what it found to be sunk."""
    track = follow(model, first, last)
    where, gone = {o: i for i, o in enumerate(track["objects"])}, track["gone"]
    groups, rate = moving(track, size), SCENE.render.fps / SCENE.render.fps_base
    SCENE.frame_set(first)
    rest = {o for o in model if not any(where[o] in of for of in groups.values())}
    still = sorted(stand([*rest, *floor]), key=lambda p: -p.area)[:60]
    lines, paths, sunk = [], [], set()
    for leader, of in groups.items():
        boxes = track["box"][:, of].reshape(len(gone), -1, 3)
        path, own = boxes.mean(1), math.sqrt(np.prod(sorted(np.ptp(boxes[0], axis=0))[1:])) or size * 0.01
        low, mine = track["low"][:, of].reshape(len(gone), -1, 3), gone[:, of].all(1)
        seen = jumpy(leader.name, path, track["turn"][:, where[leader]], own, first, mine)
        for i in of if len(of) > 1 else ():
            jumpy(track["objects"][i].name, track["box"][:, i].mean(1), None, own, first, gone[:, i], seen)
        flipped = {}
        for i, (rig, bone) in enumerate(track["bones"]):
            if rig == leader or rig in ancestors(leader):
                flipped[bone.name] = jumpy(f"{rig.name}, bone {bone.name},", track["tail"][:, i], None, own, first, mine, flipped.get(bone.parent.name if bone.parent else None, seen))
        if crashes_into := list(crashes(leader.name, path, low, own, still, first, mine)):
            sunk |= {track["objects"][i].name for i in of}
        step = np.linalg.norm(np.diff(path, axis=0), axis=1)
        travel = float(np.linalg.norm(np.ptp(path, axis=0)))
        line = f"{leader.name}: {long(step.mean() * rate)}/s on average, {long(step.max() * rate)}/s at most (frame {first + int(step.argmax()) + 1})"
        if travel > 0.5 * own:
            side, mean, worst, t = heading(path, track["turn"][:, where[leader]])
            line += f"; its own {side} side goes first, {mean:.0f} degrees off on average, {worst:.0f} at most (frame {first + t})" if mean < 60 else "; it doesn't turn to where it goes"
            lowest = low[np.arange(len(low)), low[..., 2].argmin(1)]
            far, t, what = min((*ground_below(still, p)[:1], t, ground_below(still, p)[1]) for t, p in enumerate(lowest))
            if what and not crashes_into:
                line += f"; lowest {long(far)} above {what} (frame {first + t})"
            line += f"; from the last frame back to the first {long(np.linalg.norm(path[-1] - path[0]))}, where a step is {long(step.mean())}"
            paths.append((path, {t for t, _ in leaps(path, own, mine)}))
        lines.append((travel * own, line, leader.name, boxes))  # the bird, and not its feathers
    lines.sort(key=lambda l: -l[0])
    if SCENE.camera:
        name, boxes = lines[0][2:] if lines else ("the model", track["box"][:, [where[o] for o in model]].reshape(len(gone), -1, 3))
        FOUND["camera"] = f"{name} {in_picture(track['see'], boxes, name, first)}"
    if lines:
        FOUND["motion"] = [line for _, line, *_ in lines[:4]] + ([f"and {len(lines) - 4} more that move"] if len(lines) > 4 else [])
    return paths, sunk


def path_tile(eye, box, paths):
    """One picture of where it goes, from above and in front."""
    every = np.concatenate([path for path, _ in paths] + [np.array(box)])
    look_at(eye, (every.min(0).tolist(), every.max(0).tolist()), (0.5, -1, 0.9))
    tile, inverse = picture("path", "path"), np.array(eye.matrix_world.inverted())
    for path, jumps in paths:
        at = (np.concatenate([path, np.ones((len(path), 1))], 1) @ inverse.T)[:, :2] / eye.data.ortho_scale * TILE + TILE / 2
        for t, (a, b) in enumerate(zip(at, at[1:])):
            share = t / max(1, len(at) - 2)
            colour = (0.05 + 0.9 * share, 0.3 + 0.1 * share, 0.95 - 0.9 * share)
            for s in np.linspace(0, 1, int(max(abs(b - a))) + 2):
                dot(tile, a + s * (b - a), 1, colour)
            if t % 12 == 0:
                dot(tile, a, 3, colour)
            if t in jumps:
                dot(tile, b, 5, (1, 1, 1))
    return "path: blue at the start, orange at the end, a dot every 12 frames, a white square where it jumps", tile


def dot(tile, at, wide, colour):
    x, y = (int(round(v)) for v in at)
    tile[max(0, y - wide):max(0, y + wide + 1), max(0, x - wide):max(0, x + wide + 1), :3] = colour
