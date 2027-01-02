# The second half of review_3d_scenes.py: the scenes themselves.


def flipped(obj, share):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bm.faces.ensure_lookup_table()
    bmesh.ops.reverse_faces(bm, faces=bm.faces[: int(len(bm.faces) * share)])
    bm.to_mesh(obj.data)
    bm.free()


def wall(bricks, off):
    """Bricks in one mesh, all of them touching but for the last one."""
    bm = bmesh.new()
    for i in range(bricks):
        at = (0.1 * (i % 10), 0, 0.05 * (i // 10) + (off if i == bricks - 1 else 0))
        bmesh.ops.create_cube(bm, size=1, matrix=Matrix.Translation(at) @ Matrix.Diagonal((0.1, 0.05, 0.05, 1)))
    put("wall", bm, RED)


def pot_and(part):
    pot()
    part()


def flicker():
    box("crate", (0.4, 0.4, 0.3), (0, 0, 0.15))
    box("label", (0.2, 0.1, 0.02), (0, 0, 0.29), PAPER)


def crates():
    for i, x in enumerate((0, 0.3)):
        box(f"crate {i + 1}", (0.4, 0.4, 0.4), (x, 0.1 * i, 0.2), (WOOD, RED)[i])


def stretched():
    crate = box("crate", (0.2, 0.2, 0.2), (0, 0, 0.1))
    crate.scale = (3, 1, 1)
    crate.modifiers.new("edge", "BEVEL").width = 0.02


def room():
    box("floor", (6, 6, 0.05), (0, 0, -0.025), STEEL)
    box("cupboard", (1, 0.5, 1.8), (0, 0, 0.9))
    ball("knob", 0.015, (0.2, -0.25 - 0.015 - 0.002, 1), STEEL)


def hidden_eye():
    ball("head", 0.1, (0, 0, 0.1))
    ball("eye", 0.015, (0.03, -0.07, 0.12), PAPER)


def fly(path):
    """A plane over the desk with a key at every frame, its nose to where it goes."""
    desk()
    obj, last = plane((0, 0, 0)), bpy.context.scene.frame_end
    for frame in range(1, last + 1):
        at, to = path(frame - 1, last), path(frame, last)
        obj.location, obj.rotation_euler = at, (0, 0, math.atan2(to[0] - at[0], -(to[1] - at[1])))
        obj.keyframe_insert("location", frame=frame)
        obj.keyframe_insert("rotation_euler", frame=frame)
    obj.select_set(False)


def circle(i, many):
    a = math.tau * i / many
    return 0.5 * math.cos(a), 0.3 * math.sin(a), TOP + 0.3 + 0.05 * math.sin(2 * a)


def jumps(i, many):
    x, y, z = circle(i, many)
    return (x, y, z + 0.25) if i == 20 else (x, y, z)


def dives(i, many):
    """Along the desk, and for a third of the way through its top."""
    return -0.6 + 1.2 * i / many, 0, TOP + 0.15 - 0.17 * math.sin(math.pi * i / many)


def creature():
    """A floor, feet on it, horns and eyes that stand in the flesh as they should."""
    box("floor", (3, 3, 0.02), (0, 0, -0.01), STEEL)
    ball("body", 0.2, (0, 0, 0.4))
    ball("head", 0.1, (0, -0.2, 0.62))
    rod("neck", (0, -0.08, 0.5), (0, -0.19, 0.6), 0.05, RED)
    for side, x in (("L", 1), ("R", -1)):
        rod(f"horn.{side}", (0.05 * x, -0.2, 0.695), (0.09 * x, -0.19, 0.84), 0.015, PAPER, tip=0.002)
        ball(f"eye.{side}", 0.018, (0.04 * x, -0.285, 0.65), PAPER)
        rod(f"leg.{side}", (0.1 * x, 0, 0.02), (0.1 * x, 0, 0.3), 0.04, RED)
        box(f"foot.{side}", (0.09, 0.14, 0.03), (0.1 * x, -0.03, 0.015), RED)


def table():
    """A mug with a handle that stands in its wall, a book, and a jug with water in it."""
    desk()
    pot("mug", (0, 0, TOP), 0.04, 0.1, RED)
    handle(0.036, (0, 0, TOP + 0.06))
    box("book", (0.15, 0.2, 0.03), (0.3, 0.05, TOP + 0.015), RED)
    jug = pot("jug", (-0.3, 0.05, TOP), 0.05, 0.2)
    jug.data.materials[0] = look("glass", (0.9, 0.9, 0.9), Transmission_Weight=1, Roughness=0)
    rod("water", (-0.3, 0.05, TOP + 0.005), (-0.3, 0.05, TOP + 0.12), 0.045, (0.1, 0.3, 0.5))


def lamp():
    """A lamp on its cable, under a ceiling, and one on a pole that goes into its foot."""
    box("floor", (3, 3, 0.02), (0, 0, -0.01), STEEL)
    box("ceiling", (3, 3, 0.1), (0, 0, 2.05), PAPER)
    box("table", (0.8, 0.6, 0.7), (0, 0, 0.35))
    rod("cable", (0, 0, 1.3), (0, 0, 2.01), 0.004)
    rod("shade", (0, 0, 1.15), (0, 0, 1.31), 0.15, RED, tip=0.04)
    rod("foot", (1, 0, 0), (1, 0, 0.03), 0.15, RED)
    rod("pole", (1, 0, 0.01), (1, 0, 1.5), 0.01)
    ball("bulb", 0.06, (1, 0, 1.53), PAPER)


def walker():
    """A leg with a rig: the thigh swings, and the claw hangs on its bone."""
    box("floor", (3, 3, 0.02), (0, 0, -0.01), STEEL)
    rig = bpy.data.objects.new("rig", bpy.data.armatures.new("rig"))
    bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    bone = rig.data.edit_bones.new("thigh")
    bone.head, bone.tail = (0, 0, 0.8), (0, 0, 0.1)
    bpy.ops.object.mode_set(mode="OBJECT")
    hip = box("hip", (0.3, 0.2, 0.2), (0, 0, 0.85), RED)
    for name, part in (("leg", rod("leg", (0, 0, 0.1), (0, 0, 0.8), 0.05, RED)), ("claw", rod("claw", (0, -0.03, 0.12), (0, -0.14, 0.06), 0.02, PAPER, tip=0.002))):
        part.parent = rig
        part.modifiers.new("rig", "ARMATURE").object = rig
        part.vertex_groups.new(name="thigh").add(range(len(part.data.vertices)), 1, "REPLACE")
    hip.parent = rig
    swing = rig.pose.bones["thigh"]
    swing.rotation_mode = "XYZ"
    for frame, turn in ((1, 0.3), (13, -0.3), (25, 0.3)):
        swing.rotation_euler.x = turn
        swing.keyframe_insert("rotation_euler", frame=frame)


def photo(name, round_):
    """A picture of the open scene, from `round_` degrees beside its front."""
    now, a, aim = bpy.context.scene, math.radians(round_), Vector((0, -0.05, 0.42))
    way = Vector((math.sin(a), -math.cos(a), 0.1)).normalized()
    now.camera.location, now.camera.rotation_euler = aim + 2.6 * way, way.to_track_quat("Z", "Y").to_euler()
    now.camera.data.lens, now.render.resolution_y = 60, 1500
    now.render.resolution_x, now.render.filepath = 1200, os.path.join(OUT, name + ".png")
    bpy.data.objects["floor"].hide_render = True
    bpy.ops.render.render(write_still=True)


scene("sunk", (0, 0, TOP), build=lambda: (desk(), plane((0, 0, TOP - 0.025))))
scene("hovers", (0, 0, TOP), build=lambda: (desk(), plane((0, 0, TOP + 0.015))))
scene("handle off", far=0.6, build=lambda: pot_and(lambda: handle(0.103)))
scene("handle through", far=0.6, build=lambda: pot_and(lambda: rod("handle", (-0.14, 0, 0.08), (0.14, 0, 0.08), 0.01, RED)))
scene("one brick of 61", (0.45, 0, 0.2), 1.6, lambda: wall(61, 0.1))
scene("one brick of 900", (0.45, 0, 2), 6, lambda: wall(900, 0.1))
scene("inside out", far=0.6, build=lambda: flipped(ball("ball", 0.1, (0, 0, 0.1)), 1))
scene("partly flipped", far=0.6, build=lambda: flipped(ball("ball", 0.1, (0, 0, 0.1)), 0.3))
scene("flicker", build=flicker)
scene("stretched", build=stretched)
scene("crates", far=1.5, build=crates)
scene("knob", (0, 0, 0.9), 3, room)
scene("hidden eye", far=0.6, build=hidden_eye)
scene("black", far=0.6, build=pot, sun=0, sky=0)
scene("burnt", far=0.6, build=pot, sun=400)
scene("jump", (0, 0, TOP), 2, lambda: fly(jumps), frames=48)
scene("dive", (0, 0, TOP), 2, lambda: fly(dives), frames=48)
scene("clean creature", (0, 0, 0.45), 1.3, creature)
photo("front", 20)
photo("side", -90)
bpy.data.objects["body"].scale = (1.5, 1.2, 0.7)
photo("another", 20)
scene("clean table", (0, 0, TOP), build=table)
scene("clean lamp", (0, 0, 1), 3, lamp)
scene("clean loop", (0, 0, TOP), 2, lambda: fly(circle), frames=48)
scene("clean walk", (0, 0, 0.5), 1.8, walker, frames=24)
