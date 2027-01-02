"""Renders a saved .blend for good, for Regent's `review_3d`: with its own camera, light and
size, one PNG a frame, in a Blender of its own. It never saves the file.
blender -b --factory-startup -Y file.blend --python render.py -- render.json"""
import json, os, sys, time
import bpy

JOB = json.load(open(sys.argv[sys.argv.index("--") + 1], encoding="utf8"))
SCENE, BEGAN = bpy.context.scene, time.time()
PICTURES = SCENE.render.image_settings
if hasattr(PICTURES, "media_type"):
    PICTURES.media_type = "IMAGE"  # a crash at frame 140 of a film costs all of it
PICTURES.file_format = "PNG"


# The file may be somebody else's, and a node in it writes pictures wherever it says.
for TREE in [getattr(SCENE, "compositing_node_group", None), getattr(SCENE, "node_tree", None), *bpy.data.node_groups]:
    for NODE in [node for node in (TREE.nodes if TREE else []) if node.type == "OUTPUT_FILE"]:
        TREE.nodes.remove(NODE)


def file(frame):
    return os.path.join(JOB["to"], f"{frame:04d}.png")


def missing(frame):
    """Also when it is older than the model: it shows the one before."""
    return not os.path.exists(file(frame)) or os.path.getmtime(file(frame)) < os.path.getmtime(bpy.data.filepath)


def main():
    frames = list(range(SCENE.frame_start, SCENE.frame_end + 1, SCENE.frame_step)) if JOB["all"] else JOB["frames"] or [SCENE.frame_current]
    left = [frame for frame in frames if missing(frame)]
    found = {"frames": len(frames), "rendered_now": 0, "missing": len(left)}

    def keep():
        with open(JOB["out"], "w", encoding="utf8") as out:
            json.dump(found, out)

    if not SCENE.camera:
        found["error"] = "There is no camera, so there is nothing to render."
        left = []
    keep()
    for number, frame in enumerate(left, 1):
        SCENE.frame_set(frame)
        SCENE.render.filepath = half = os.path.join(JOB["to"], "unfinished.png")
        bpy.ops.render.render(write_still=True)
        os.replace(half, file(frame))
        found.update(rendered_now=number, missing=len(left) - number, last_frame=frame)
        keep()
        if time.time() - BEGAN > JOB["seconds"]:
            break


main()
