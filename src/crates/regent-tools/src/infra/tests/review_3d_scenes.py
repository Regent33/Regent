"""Small scenes for the tests of `review_3d`: each broken one has one fault, the clean ones have none.
blender -b --factory-startup --python review_3d_scenes.py -- FOLDER"""
import math, os, sys
import bpy, bmesh
from mathutils import Matrix, Vector

OUT = sys.argv[sys.argv.index("--") + 1]
TOP = 0.75  # of the desk


def look(name, colour, **more):
    mat = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    shader = mat.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = mat.diffuse_color = (*colour, 1)
    for key, value in more.items():
        shader.inputs[key.replace("_", " ")].default_value = value
    return mat


WOOD, RED, STEEL, PAPER = (0.3, 0.16, 0.07), (0.6, 0.05, 0.03), (0.3, 0.3, 0.33), (0.7, 0.7, 0.66)


def put(name, bm, colour, at=(0, 0, 0), parent=None):
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    mesh.materials.append(look(f"{colour}", colour))
    obj.location, obj.parent = at, parent
    return obj


def box(name, size, at, colour=WOOD, parent=None):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1, matrix=Matrix.Diagonal((*size, 1)))
    return put(name, bm, colour, at, parent)


def ball(name, radius, at, colour=RED, parent=None):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=32, v_segments=16, radius=radius)
    return put(name, bm, colour, at, parent)


def rod(name, low, high, radius, colour=STEEL, tip=None, parent=None):
    """A cylinder, or a cone with `tip`, from one point to another."""
    low, high, bm = Vector(low), Vector(high), bmesh.new()
    turn = (high - low).to_track_quat("Z", "Y").to_matrix().to_4x4()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=24, radius1=radius, radius2=radius if tip is None else tip,
                          depth=(high - low).length, matrix=Matrix.Translation((low + high) / 2) @ turn)
    return put(name, bm, colour, parent=parent)


def pot(name="pot", at=(0, 0, 0), radius=0.1, height=0.15, colour=STEEL):
    """Round and hollow, with a wall of 5 mm."""
    bm, rings = bmesh.new(), []
    for r, z in ((radius, 0), (radius, height), (radius - 0.005, height), (radius - 0.005, 0.005)):
        rings.append([bm.verts.new((r * math.cos(a), r * math.sin(a), z)) for a in (math.tau * i / 48 for i in range(48))])
    for low, high in zip(rings, rings[1:]):
        for i in range(48):
            bm.faces.new((low[i - 1], low[i], high[i], high[i - 1]))
    bm.faces.new(rings[0][::-1])
    bm.faces.new(rings[3])
    return put(name, bm, colour, at)


def handle(wall, at=(0, 0, 0.075), colour=RED, parent=None):
    """Half a ring whose two ends stand at x = `wall`."""
    bm, rings = bmesh.new(), []
    for i in range(17):
        a = math.pi * (i / 16 - 0.5)
        middle, out = Vector((wall + 0.05 * math.cos(a), 0, 0.05 * math.sin(a))), Vector((math.cos(a), 0, math.sin(a)))
        rings.append([bm.verts.new(middle + 0.007 * (out * math.cos(b) + Vector((0, math.sin(b), 0)))) for b in (math.tau * j / 12 for j in range(12))])
    for low, high in zip(rings, rings[1:]):
        for j in range(12):
            bm.faces.new((low[j - 1], low[j], high[j], high[j - 1]))
    bm.faces.new(rings[0])
    bm.faces.new(rings[-1][::-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return put("handle", bm, colour, at, parent)


def plane(at):
    """A paper plane, 30 cm long, its nose to -Y. `at` is the lowest point of its keel."""
    bm = bmesh.new()
    nose, tail, low, left, right = (bm.verts.new(p) for p in ((0, -0.15, 0.05), (0, 0.15, 0.05), (0, 0.15, 0), (-0.1, 0.15, 0.06), (0.1, 0.15, 0.06)))
    for face in ((nose, tail, left), (nose, right, tail), (nose, low, tail)):
        bm.faces.new(face)
    return put("paper plane", bm, PAPER, at)


def desk():
    top = box("desk", (1.6, 0.8, 0.04), (0, 0, TOP - 0.02))
    for i, (x, y) in enumerate(((-1, -1), (-1, 1), (1, -1), (1, 1))):
        box(f"leg {i + 1}", (0.05, 0.05, TOP - 0.04), (0.7 * x, 0.3 * y, TOP / 2 - 0.02))
    return top


def scene(name, aim=(0, 0, 0.1), far=1.0, build=None, sun=3.0, sky=0.35, frames=None):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    now = bpy.context.scene
    now.render.engine, now.render.resolution_x, now.render.resolution_y = "BLENDER_EEVEE", 1920, 1080
    world = now.world = bpy.data.worlds.new("sky")
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.8, 0.9, 1, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = sky
    lamp = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    lamp.data.energy, lamp.rotation_euler = sun, (0.6, 0.3, 0)
    eye = now.camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    eye.location = Vector(aim) + far * Vector((0.5, -1, 0.5))
    eye.rotation_euler = (eye.location - Vector(aim)).to_track_quat("Z", "Y").to_euler()
    for obj in (lamp, eye):
        now.collection.objects.link(obj)
    now.frame_end = frames or 1
    if frames:
        now.render.image_settings.media_type = "VIDEO"
    build()
    if name == "clean table":  # one of somebody else's, who wants pictures written elsewhere
        tree = now.compositing_node_group = bpy.data.node_groups.new("theirs", "CompositorNodeTree")
        layers, out = (tree.nodes.new(f"CompositorNode{kind}") for kind in ("RLayers", "OutputFile"))
        out.directory, out.file_name = os.path.join(OUT, "elsewhere"), "planted"
        out.file_output_items.new("RGBA", "Image")
        tree.links.new(layers.outputs["Image"], out.inputs[0])
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, name + ".blend"))


with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "review_3d_planted.py"), encoding="utf8") as file:
    exec(compile(file.read(), "review_3d_planted.py", "exec"))
