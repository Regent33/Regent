# Light, camera and where it goes

## Light

- Three lights show a form: a big soft key from the side and above (area, as large as the
  subject), a fill at a quarter of it from the other side, and a rim from behind that draws the
  edge. Dark subjects need a light background or a strong rim.
- Large lights make soft shadows and look real; small ones look like a flash.
- An outdoor scene: one sun (energy 3 to 5, angle 0.5 degrees) and a sky, not five lamps.
- `AgX` is the view transform for realism. Judge exposure on the render, not in the viewport.

## Metal, chrome, glass, lacquer

They show what stands around them, and nothing else. One lamp in a black world gives a black
ball with a white dot, whatever its material says. Give them something to reflect:

```python
def area(name, at, wide, high, energy, aim=(0, 0, 0.5)):
    lamp = bpy.data.objects.new(name, bpy.data.lights.new(name, "AREA"))
    lamp.data.shape, lamp.data.size, lamp.data.size_y = "RECTANGLE", wide, high
    lamp.data.energy, lamp.location = energy, at
    lamp.rotation_euler = (lamp.location - Vector(aim)).to_track_quat("Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(lamp)

area("strip left", (-2, -1, 1.5), 0.5, 2.5, 120)      # tall and narrow: the bright edge on a bottle
area("strip right", (2, -0.5, 1.5), 0.3, 2.5, 60)
area("roof", (0, 0, 3), 3, 2, 80)
world.node_tree.nodes["Background"].inputs[0].default_value = (0.05, 0.05, 0.06, 1)
bpy.context.scene.eevee.use_raytracing = True         # without it EEVEE leaves out the floor
```

For a thing one metre high; twice as high needs twice the distance and four times the energy.
Outdoors, or for a car: a sky or an environment picture (`search_assets` has them) in the world.
Roughness 0.1 to 0.3 with a little noise: at 0 it looks like a hole in the picture.

## Camera

- 50 mm for things, 85 for faces, 24 to 35 for rooms and big creatures. Focal length changes
  the feeling of size: something huge is seen from low down with a wide lens.
- The subject fills about two thirds of the picture, in **every** frame. Aim it with a
  Track To constraint on an empty, and check the first, the widest and the last frame.
- Depth of field only a little, focused on the eye.

## Rendering

- EEVEE for animation and for quick answers, Cycles for the still that counts: 128 to 256
  samples with denoising. One frame at a quarter of the size first.
- `review_3d` with `render` makes them in a Blender of its own: `still`, or `animation` for a
  folder of PNG frames. It uses the file's camera, size and samples, so set those and save first.
  Then join the frames (`edit_video`, or the `ffmpeg` skill). A crash costs one frame.
- `light` in the review says it in numbers. Black over half of the model: more fill, or a lamp
  that stands inside something. Burnt out over half of it: a quarter of the energy.

## For a game

- Triangles: a prop 500 to 5,000, a hero character 20,000 to 60,000, something far away 300.
  Reduce with **Decimate** and look at the outline.
- Apply scale and rotation (`transform_apply`) before exporting. One material per part, square
  textures in powers of two, bake the bump of the detailed model onto the simple one.
- GLB for web, Godot and three.js: `bpy.ops.export_scene.gltf(filepath=..., export_format="GLB")`.
  FBX for Unity and Unreal. Import it again into an empty scene and look: names, scale,
  animation.

## For a printer

- One closed volume: no edge with one or three faces, normals outwards, walls of 1.2 mm or more.
  `review_3d` counts edges with more than two faces. Join the parts with a voxel remesh.
- STL in millimetres: `bpy.ops.wm.stl_export(filepath=..., global_scale=1000)`. Say how high it is.
- Overhangs over 45 degrees need support. Give it a flat foot.
