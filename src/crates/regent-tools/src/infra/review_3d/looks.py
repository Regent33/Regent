# The pictures: from all sides, in its poses, and last in its real light.


def views(eye, box, frame):
    sides = {"front": (0, -1, 0.12), "side": (1, 0, 0.12), "back": (-0.7, 1, 0.45), "top": (0, -0.05, 1), "front quarter": (0.8, -1, 0.35)}
    for name, way in sides.items():
        look_at(eye, box, way)
        yield f"{name}, frame {frame}", picture(name.split()[-1], name)


def light(frame, raw, mask):
    """How much of the picture, and of the model in it, has no form left: black, or burnt out."""
    seen = raw[::4, ::4][: mask.shape[0], : mask.shape[1], :3]
    model = seen[mask[: seen.shape[0], : seen.shape[1]]]
    if not len(model):
        return fault(0, f"frame {frame}: its camera sees nothing of the model")
    share = {}
    for name, flat in (("black", lambda c: c.max(-1) < 0.03), ("burnt out", lambda c: c.min(-1) > 0.97)):
        share[name] = whole, its = float(flat(seen).mean()), float(flat(model).mean())
        if its > 0.5 or whole > 0.9 and its > 0.2:  # a rocket in space is black around it
            fault(0, f"frame {frame}: the picture is {name}, {whole:.0%} of it and {its:.0%} of the model")
    parts = (f"{name} {whole:.0%}, of the model {its:.0%}" for name, (whole, its) in share.items())
    FOUND.setdefault("light", []).append(f"frame {frame}: {'; '.join(parts)}")
    return None


def looks(model, done, boxes, wanted, paths, own, eye, now):
    render, frames = SCENE.render, list(done)
    engine, clear = render.engine, render.film_transparent
    theirs = {name: getattr(render, name) for name in ("use_border", "use_compositing", "use_sequencer")}
    wide, high = render.resolution_x * render.pixel_aspect_x, render.resolution_y * render.pixel_aspect_y
    wide, high = (max(16, round(1280 * side / max(wide, high))) for side in (wide, high))
    box, tiles = boxes[frames[0]], []
    alone(model)
    plain(render)
    SCENE.camera = eye
    SCENE.frame_set(frames[0])
    before = os.path.join(OUT, "before.npz")
    if os.path.exists(before):
        old = np.load(before)
        new = outlines(old["box"].tolist())
        FOUND["outline_changed"] = {n: f"{1 - (new[n] & old[n]).sum() / max(1, (new[n] | old[n]).sum()):.0%}" for n in new}
    references(eye, done, tiles)
    SCENE.frame_set(frames[0])
    tiles += views(eye, box, frames[0])
    sheet(tiles)
    poses = [f for f in frames if f != frames[0]]
    if paths:
        SCENE.frame_set(frames[0])
        tiles.append(path_tile(eye, box, paths))
    most = max(len(wanted), (12 if len(tiles) < 9 else 16) - len(tiles) - 2)
    for frame in (wanted or poses[:: max(1, math.ceil(len(poses) / max(1, most)))])[:most]:
        SCENE.frame_set(frame)
        look_at(eye, boxes.get(frame, box), (0.8, -1, 0.35))  # it flies, and spreads its wings
        tiles.append((f"front quarter, frame {frame}", picture(f"pose{frame}", f"frame {frame}")))
    sheet(tiles)
    if own is None:
        return
    SCENE.camera, masks = own, {}
    at = list(dict.fromkeys((wanted or [now, frames[len(frames) // 2]])[:2]))
    for frame in at:
        SCENE.frame_set(frame)
        masks[frame] = shoot("mask", math.ceil(wide / 4), math.ceil(high / 4))[..., 3] > 0.5
    alone(model, hide=False)
    # Last, because fire and smoke can take Blender down with them.
    render.engine, render.film_transparent = engine if engine != "BLENDER_WORKBENCH" else "BLENDER_EEVEE", clear
    for name, value in theirs.items():
        setattr(render, name, value)
    if engine == "CYCLES":
        SCENE.cycles.samples, SCENE.cycles.use_denoising, SCENE.cycles.time_limit = 32, True, 25
    elif hasattr(SCENE.eevee, "taa_render_samples"):
        SCENE.eevee.taa_render_samples = 16
    FOUND["real_look"] = "Blender stopped while it rendered this file for real. The other pictures are from its quick view."
    for frame in at:
        SCENE.frame_set(frame)
        keep()
        raw = shoot("look", wide, high)
        light(frame, raw, masks[frame])
        tiles.append((f"real light and materials, its own camera, frame {frame}", square(raw)))
        if frame == at[0]:
            save(raw, "last_look")
    del FOUND["real_look"]
    sheet(tiles)
