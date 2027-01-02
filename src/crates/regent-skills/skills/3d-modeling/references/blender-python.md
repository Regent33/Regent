# Blender 5 through the connector

Every line here was run in Blender 5.3. Check `bpy.app.version` when something is missing.

## Work through the connector

- One call does one thing and prints what you need to know next. Not 300 lines at once:
  when line 280 fails, the scene is half built.
- Give everything a name, and build so that a second run replaces the first:

```python
def fresh(name):
    old = bpy.data.objects.get(name)
    if old:
        bpy.data.objects.remove(old, do_unlink=True)
```

- Prefer `bpy.data` to `bpy.ops`. An operator needs the right mode, selection and active
  object, and in a background Blender some have no window to work with.
- **Save after each step that worked:** `bpy.ops.wm.save_as_mainfile(filepath=...)`. Blender
  can crash, above all while it renders smoke. Whatever wasn't saved is gone, and so is
  the connector.
- Paths go in the project's artifacts folder. Files in Temp can't be opened afterwards.
- Final renders, simulations and anything heavy: a second Blender, from the saved file,
  one at a time. Never several at once: they share the graphics memory with the person's own
  window and take it down.
- **"Could not connect" before you began:** Blender is closed, or its add-on isn't connected.
  Say so, once. Don't retry in a loop.
- **The connection is lost while you work:** Blender has crashed or was closed, and what wasn't
  saved is gone. Open the version you saved last, once (`computer_use`, `open` with its path),
  and ask for `get_scene_info`. When it answers, compare `bpy.data.filepath` with the version
  you meant, build again what came after it, in smaller steps, and go on. When it doesn't
  answer, don't open a second window: say which version is saved and what is missing in it.
  `review_3d` works without the connection.
- A call ends after a minute. Whatever takes longer goes to `review_3d` with `render`.

## What changed, and breaks older code

| Older code | Blender 5 |
| --- | --- |
| `action.fcurves` | `action.layers[0].strips[0].channelbag(obj.animation_data.action_slot).fcurves` |
| engine `BLENDER_EEVEE_NEXT` | `BLENDER_EEVEE` |
| `mat.use_nodes = True` | not needed: `mat.node_tree` is there from the start |
| `scene.node_tree` | `scene.compositing_node_group` |
| Principled `Specular`, `Emission`, `Transmission`, `Subsurface`, `Clearcoat` | `Specular IOR Level`, `Emission Color` + `Emission Strength`, `Transmission Weight`, `Subsurface Weight`, `Coat Weight` |
| noise texture output `Fac` | `Factor` (5.3); ask with `.outputs[0]` and both work |
| `mesh.use_auto_smooth` | `bpy.ops.object.shade_auto_smooth(angle=0.61)` |
| `eevee.use_bloom` | a Glare node in the compositor |

## Reading a mesh as it is seen

```python
deps = bpy.context.evaluated_depsgraph_get()
mesh = bpy.data.meshes.new_from_object(obj.evaluated_get(deps))   # modifiers applied
```

`foreach_get` and `foreach_set` with numpy for anything over a few thousand vertices.

## Animation without surprises

```python
bone = rig.pose.bones["chest"]
bone.rotation_mode = "XYZ"                      # quaternions flip when keyed by hand
bone.rotation_euler.x = 0.5
bone.keyframe_insert("rotation_euler", frame=25)
bag = rig.animation_data.action.layers[0].strips[0].channelbag(rig.animation_data.action_slot)
for curve in bag.fcurves:
    curve.modifiers.new("CYCLES")               # a loop: first and last key the same
```

## Leave it ready to look at

```python
scene.frame_set(88)
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == "VIEW_3D":
            area.spaces[0].shading.type = "MATERIAL"     # or RENDERED for fire and glow
            area.spaces[0].region_3d.view_perspective = "CAMERA"
bpy.ops.file.pack_all()
```
