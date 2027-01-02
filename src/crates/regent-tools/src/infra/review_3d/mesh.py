# What is said about the file, and what is wrong with the meshes themselves.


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


def turned(part, parts):
    """`inside out`, `partly` or nothing. A shell inside another one, as a hollow ball has, looks inwards."""
    way, edge = part.edges
    _, of, sides = np.unique(edge, return_inverse=True, return_counts=True)
    plain = way[sides[of] == 2]
    if len(np.unique(plain)) < len(plain):
        return "partly"
    if not part.closed:
        return None
    a, b, c = (part.at[part.tris[:, i]] - part.low for i in range(3))
    space = np.einsum("ij,ij->i", a, np.cross(b, c)).sum() * (1 if part.obj.matrix_world.determinant() > 0 else -1)
    shell = any(p.obj == part.obj and p is not part and (p.low <= part.low).all() and (p.high >= part.high).all() for p in parts)
    return "inside out" if space < 0 and not shell else None


def stretched(obj):
    """A scale that stands on the object and not in its mesh. Copies of one mesh, and what grows
    while it moves, have it on purpose."""
    if obj.type != "MESH" or obj.data.users > 1 or max(abs(s - 1) for s in obj.scale) < 0.01:
        return False
    return not any(c.data_path == "scale" for c in curves(obj))


def curves(obj):
    held = obj.animation_data
    if not held or not held.action:
        return []
    bags = [s.channelbag(held.action_slot) for l in held.action.layers for s in l.strips if held.action_slot]
    return [c for bag in bags if bag for c in bag.fcurves]


def bad_meshes(parts):
    for what, line in (("inside out", "is inside out: its faces look inwards"), ("partly", "has faces that look inwards among those that look out")):
        names = [p.name for p in parts if turned(p, parts) == what]
        for title, _ in together(names)[:4]:
            fault(5, f"{title} {line} (recalculate the normals)")
    wrong = [o for o in dict.fromkeys(p.obj for p in parts) if stretched(o)]
    if wrong:
        worst = max(wrong, key=lambda o: max(abs(s - 1) for s in o.scale))
        more = f" and {len(wrong) - 1} more" if len(wrong) > 1 else ""
        fault(7, f"{worst.name}{more}: the scale {tuple(round(s, 2) for s in worst.scale)} isn't applied, so bevels and exports come out wrong")
