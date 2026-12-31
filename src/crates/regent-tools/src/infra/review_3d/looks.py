# The second half of review.py: what is said about the file, and the pictures.


def plain(render):
    """Blender's quick view: shape and colour, without light, glow or fire."""
    render.engine = "BLENDER_WORKBENCH"
    shading = SCENE.display.shading
    shading.light, shading.color_type = "STUDIO", "MATERIAL"
    shading.show_cavity, shading.show_shadows = True, False
    render.film_transparent, render.image_settings.color_mode = True, "RGBA"


def about(moves):
    meshes = [o for o in SCENE.objects if o.type == "MESH"]
    FOUND["faces"] = sum(len(o.data.polygons) for o in meshes)
    FOUND["frames"] = [SCENE.frame_start, SCENE.frame_end] if moves else None
    FOUND["opens_at_frame"] = SCENE.frame_current
    bare = [o.name for o in meshes if not o.hide_render and not any(s.material for s in o.material_slots)]
    if bare:
        say(f"Without a material: {', '.join(bare[:8])}")
    lost = [i.name for i in bpy.data.images if i.source == "FILE" and not i.packed_file and not os.path.exists(bpy.path.abspath(i.filepath))]
    if lost:
        say(f"Pictures that are missing on this computer: {', '.join(lost[:8])}")
    if not SCENE.camera:
        say("There is no camera, so F12 renders nothing.")
    if not any(o.type == "LIGHT" for o in SCENE.objects):
        say("There is no light in the scene.")
    windows = [w for m in bpy.data.window_managers for w in m.windows]
    views = [a.spaces[0].shading.type for w in windows for a in w.screen.areas if a.type == "VIEW_3D"]
    if views and all(view in ("SOLID", "WIREFRAME") for view in views):
        say("The file opens in Solid view: glow, fire, smoke and most of the materials don't show there. "
            "Set the 3D view to MATERIAL or RENDERED before the last save.")
    broken = 0
    for obj in meshes:
        sides = np.empty(len(obj.data.loops), np.int64)
        obj.data.loops.foreach_get("edge_index", sides)
        broken += int((np.bincount(sides) > 2).sum()) if len(sides) else 0
    if broken:
        say(f"{broken} edges have more than two faces: shading and smoothing go wrong there.")


def alone(model, hide=True):
    """The floor, the backdrop and the smoke, out of the quick view and back."""
    for obj in SCENE.objects:
        if obj.type != "CAMERA" and obj not in model and (not obj.hide_render if hide else obj.get("regent")):
            obj["regent"], obj.hide_render = hide, hide


def outlines(box):
    """The outline from three sides, against the file it was made from."""
    render, seen = SCENE.render, {}
    render.use_stamp = False
    for name, way in (("front", (0, -1, 0)), ("side", (1, 0, 0)), ("top", (0, 0, 1))):
        look_at(SCENE.camera, box, way)
        render.resolution_x = render.resolution_y = 256
        render.filepath = os.path.join(OUT, f"outline-{name}.png")
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(render.filepath)
        raw = np.empty(256 * 256 * 4, np.float32)
        image.pixels.foreach_get(raw)
        seen[name] = raw[3::4] > 0.5
        bpy.data.images.remove(image)
    return seen


def main():
    model = shown()
    if not model:
        FOUND["error"] = "There is nothing to see in this file: no mesh that is rendered."
        return keep()
    moves = any(a.users for a in bpy.data.actions) and SCENE.frame_end > SCENE.frame_start
    first, last, now = SCENE.frame_start, SCENE.frame_end, SCENE.frame_current
    wanted = [f for f in JOB.get("frames") or [] if first <= f <= last]
    spread = [round(first + (last - first) * i / 7) for i in range(8)] if moves else [now]
    frames = sorted(set(wanted + spread)) if moves else [now]
    own, render = SCENE.camera, SCENE.render
    engine = render.engine
    eye = bpy.data.objects.new("review", bpy.data.cameras.new("review"))
    SCENE.collection.objects.link(eye)
    alone(model)
    if JOB.get("outline_only"):
        plain(render)
        SCENE.camera = eye
        SCENE.frame_set(first if moves else now)
        cloud = np.array([o.matrix_world @ Vector(c) for o in model for c in o.bound_box])
        box = (cloud.min(0).tolist(), cloud.max(0).tolist())
        np.savez(os.path.join(OUT, "before.npz"), box=np.array(box), **outlines(box))
        return None
    about(moves)
    boxes = measure(model, frames)
    box = boxes[frames[0]]
    keep()
    plain(render)
    SCENE.camera = eye
    SCENE.frame_set(frames[0])
    before = os.path.join(OUT, "before.npz")
    if os.path.exists(before):
        old = np.load(before)
        new = outlines(old["box"].tolist())
        FOUND["outline_changed"] = {n: f"{1 - (new[n] & old[n]).sum() / max(1, (new[n] | old[n]).sum()):.0%}" for n in new}
    render.use_stamp = True
    for part in ("date", "time", "render_time", "frame", "camera", "lens", "scene", "filename", "marker", "sequencer_strip", "memory", "hostname"):
        if hasattr(render, f"use_stamp_{part}"):
            setattr(render, f"use_stamp_{part}", False)
    render.stamp_font_size = 15
    render.image_settings.file_format = "PNG"
    tiles = []
    if JOB.get("reference"):
        tiles.append(("the reference", pixels(JOB["reference"], TILE)))
    sides = {"front": (0, -1, 0.12), "side": (1, 0, 0.12), "back": (-0.7, 1, 0.45), "top": (0, -0.05, 1)}
    for name, way in sides.items():
        look_at(eye, box, way)
        tiles.append((f"{name}, frame {frames[0]}", picture(name, name)))
    look_at(eye, box, (0.8, -1, 0.35))
    tiles.append((f"front quarter, frame {frames[0]}", picture("quarter", "front quarter")))
    sheet(tiles)
    poses = [f for f in frames if f != frames[0]]
    most = 12 - len(tiles) - 2
    for frame in (wanted or poses[:: max(1, math.ceil(len(poses) / most))])[:most]:
        SCENE.frame_set(frame)
        look_at(eye, boxes.get(frame, box), (0.8, -1, 0.35))  # it flies, and spreads its wings
        tiles.append((f"front quarter, frame {frame}", picture(f"pose{frame}", f"frame {frame}")))
    sheet(tiles)
    if own is None:
        return None
    alone(model, hide=False)
    render.film_transparent = False
    # Last, because fire and smoke can take Blender down with them.
    SCENE.camera, render.engine = own, engine if engine != "BLENDER_WORKBENCH" else "BLENDER_EEVEE"
    if engine == "CYCLES":
        SCENE.cycles.samples, SCENE.cycles.use_denoising = 24, True
    elif hasattr(SCENE.eevee, "taa_render_samples"):
        SCENE.eevee.taa_render_samples = 16
    looks = (wanted or [now, frames[len(frames) // 2]])[:2]
    FOUND["real_look"] = "Blender stopped while it rendered this file for real. The other pictures are from its quick view."
    for frame in dict.fromkeys(looks):
        SCENE.frame_set(frame)
        keep()
        tiles.append((f"real light and materials, its own camera, frame {frame}", picture(f"look{frame}", f"real look, frame {frame}")))
    del FOUND["real_look"]
    sheet(tiles)
    return None


main()
