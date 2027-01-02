"""Looks at a saved .blend from all sides, for Regent's `review_3d`. Runs in a Blender of
its own, without a window. It never saves the file. The other scripts beside it are its parts.
blender -b --factory-startup -Y file.blend --python review.py -- job.json"""
import functools, json, math, os, re, sys, time
import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

JOB = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf8"))
OUT, TILE, COLUMNS = JOB["out"], 400, 4
SCENE, BEGAN = bpy.context.scene, time.time()
FOUND, FAULTS = {"faults": [], "notes": []}, []
# The last look renders with the file's own nodes, and one may write pictures anywhere (render.py).
for TREE in [getattr(SCENE, "compositing_node_group", None), getattr(SCENE, "node_tree", None), *bpy.data.node_groups]:
    for NODE in [node for node in (TREE.nodes if TREE else []) if node.type == "OUTPUT_FILE"]:
        TREE.nodes.remove(NODE)


def say(line):
    if line not in FOUND["notes"]:
        FOUND["notes"].append(line)


def fault(rank, line):
    """Something that is wrong. The lower its rank, the sooner an eye sees it."""
    FAULTS.append((rank, line))
    lines = [line for _, line in sorted(FAULTS, key=lambda f: f[0])]
    FOUND["faults"] = lines[:12] + ([f"and {len(lines) - 12} more"] if len(lines) > 12 else [])


def keep():
    with open(os.path.join(OUT, "found.json"), "w", encoding="utf8") as file:
        json.dump(FOUND, file)


def late(seconds, since=BEGAN):
    return time.time() - since > seconds


def measure(model, floor, frames):
    """Goes through the frames: what touches, what cuts, and what the camera sees of a still."""
    hangs, found, air, unseen, done = {}, {}, [], [], {}
    for frame in frames:
        if late(35):
            say(f"Only the frames before {frame} were measured: the model is heavy.")
            break
        SCENE.frame_set(frame)
        parts, ground = stand(model), stand(floor)
        if not parts:
            continue
        for part in ground:
            part.floor = True
        both = parts + ground
        near = pairs(both)
        if not done:
            bad_meshes(parts)
            for i, j in near:
                if late(12):
                    say("Not every pair of parts was looked at for faces that flicker.")
                    break
                if flickers(*sorted((both[i], both[j]), key=lambda p: p.area), both):
                    fault(6, f"{both[i].name} and {both[j].name} have faces in the same place, and flicker")
        for name, how in loose(parts, [(i, j) for i, j in near if max(i, j) < len(parts)], ground).items():
            hangs.setdefault(name, {})[frame] = how
        if ground:
            air.append(hovers(parts, ground))
        cuts(both, near, frame, found)
        if SCENE.camera and len(frames) == 1:
            cloud = np.concatenate([p.points for p in parts])
            seen = [world_to_camera_view(SCENE, SCENE.camera, Vector(p)) for p in cloud[:: max(1, len(cloud) // 400)]]
            share = sum(0 <= p.x <= 1 and 0 <= p.y <= 1 and p.z > 0 for p in seen) / len(seen)
            if share < 0.7:
                unseen.append(f"frame {frame}: {share:.0%} of it in the picture")
        done[frame] = parts, ground
    for what, name, _ in found:
        if what == "hidden":
            hangs.pop(name, None)
    hanging(hangs, done)
    above(air)
    if unseen:
        FOUND["camera_misses"] = unseen
    return done, found


def box_of(parts):
    return np.min([p.low for p in parts], 0).tolist(), np.max([p.high for p in parts], 0).tolist()


def main():
    model, floor = shown()
    if not model:
        FOUND["error"] = "There is nothing to see in this file: no mesh that is rendered."
        return keep()
    moves = any(a.users for a in bpy.data.actions) and SCENE.frame_end > SCENE.frame_start
    first, last, now = SCENE.frame_start, SCENE.frame_end, SCENE.frame_current
    wanted = [f for f in JOB.get("frames") or [] if first <= f <= last]
    spread = [round(first + (last - first) * i / 7) for i in range(8)] if moves else [now]
    frames = sorted(set(wanted + spread)) if moves else [now]
    own, render = SCENE.camera, SCENE.render
    eye = bpy.data.objects.new("review", bpy.data.cameras.new("review"))
    SCENE.collection.objects.link(eye)
    if JOB.get("outline_only"):
        alone(model)
        plain(render)
        SCENE.camera = eye
        SCENE.frame_set(first if moves else now)
        box = tuple(corner.tolist() for corner in span(model))
        np.savez(os.path.join(OUT, "before.npz"), box=np.array(box), **outlines(box))
        return None
    about(moves)
    done, found = measure(model, floor, frames)
    boxes = {frame: box_of(parts) for frame, (parts, _) in done.items()}
    FOUND["size"] = [round(b - a, 3) for a, b in zip(*boxes[frames[0]])]
    paths, sunk = course(model, floor, math.dist(*boxes[frames[0]]), first, last) if moves else ([], set())
    standing({key: line for key, line in found.items() if key[0] != "sunk" or key[1] not in sunk}, done)
    keep()
    return looks(model, done, boxes, wanted, paths, own, eye, now)


for part in ("parts", "contact", "cuts", "mesh", "motion", "course", "pictures", "references", "looks"):
    with open(os.path.join(OUT, part + ".py"), encoding="utf8") as file:
        exec(compile(file.read(), part + ".py", "exec"))
main()
