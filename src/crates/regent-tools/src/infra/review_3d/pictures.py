# Cameras, quick pictures, and the sheet they go on.


def plain(render):
    """Blender's quick view: shape and colour, without light, glow or fire."""
    render.engine = "BLENDER_WORKBENCH"
    render.use_border = render.use_compositing = render.use_sequencer = False
    shading = SCENE.display.shading
    shading.light, shading.color_type = "STUDIO", "MATERIAL"
    shading.show_cavity, shading.show_shadows = True, False
    if hasattr(render.image_settings, "media_type"):
        render.image_settings.media_type = "IMAGE"  # a scene that makes a film has no PNG to choose
    render.image_settings.file_format, render.stamp_font_size = "PNG", 15
    render.film_transparent, render.image_settings.color_mode = True, "RGBA"
    for part in ("date", "time", "render_time", "frame", "camera", "lens", "scene", "filename", "marker", "sequencer_strip", "memory", "hostname"):
        if hasattr(render, f"use_stamp_{part}"):
            setattr(render, f"use_stamp_{part}", False)


def alone(model, hide=True):
    """The floor, the backdrop and the smoke, out of the quick view and back."""
    for obj in SCENE.objects:
        if obj.type != "CAMERA" and obj not in model and (not obj.hide_render if hide else obj.get("regent")):
            obj["regent"], obj.hide_render = hide, hide


def look_at(camera, box, way):
    """From `way`, so near that the whole box just fits."""
    middle, size = Vector([(a + b) / 2 for a, b in zip(*box)]), math.dist(*box)
    turn = Vector(way).normalized().to_track_quat("Z", "Y")
    corners = [turn.inverted() @ (Vector((x, y, z)) - middle) for x in (box[0][0], box[1][0]) for y in (box[0][1], box[1][1]) for z in (box[0][2], box[1][2])]
    camera.data.type, camera.data.clip_end = "ORTHO", size * 20
    camera.data.ortho_scale = 2.1 * max(max(abs(c.x), abs(c.y)) for c in corners)
    camera.location = middle + turn @ Vector((0, 0, size * 3))
    camera.rotation_euler = turn.to_euler()


def shoot(name, wide=TILE, high=None, label=None):
    """Renders what the camera sees: its pixels from the bottom row up, red, green, blue and how solid."""
    render = SCENE.render
    render.resolution_x, render.resolution_y, render.resolution_percentage = wide, high or wide, 100
    render.use_stamp = bool(label)
    render.use_stamp_note, render.stamp_note_text = True, label or ""
    render.filepath = os.path.join(OUT, name + ".png")
    bpy.ops.render.render(write_still=True)
    return load(render.filepath)


def load(path):
    image = bpy.data.images.load(path)
    width, height = image.size
    raw = np.empty(width * height * 4, np.float32)
    image.pixels.foreach_get(raw)
    bpy.data.images.remove(image)
    return raw.reshape(height, width, 4)


def square(raw, tile=TILE):
    """The picture in a square, in its own shape. What is see-through stands on a light
    grey: a dark model got lost on black."""
    height, width = raw.shape[:2]
    scale = max(width, height) / tile
    high, wide = max(1, int(height / scale)), max(1, int(width / scale))
    rows, columns = (np.arange(high) * scale).astype(int), (np.arange(wide) * scale).astype(int)
    seen, whole = raw[rows][:, columns], np.zeros((tile, tile, 4), np.float32)
    seen[..., :3] = seen[..., :3] * seen[..., 3:] + 0.62 * (1 - seen[..., 3:])
    whole[(tile - high) // 2:][:high, (tile - wide) // 2:][:, :wide] = seen
    whole[..., 3] = 1
    return whole


def picture(name, label):
    return square(shoot(name, label=label))


def outline(box, way, name="outline", size=256):
    look_at(SCENE.camera, box, way)
    return shoot(name, size)[..., 3] > 0.5


def outlines(box):
    """The outline from three sides, against the file it was made from."""
    return {name: outline(box, way) for name, way in (("front", (0, -1, 0)), ("side", (1, 0, 0)), ("top", (0, 0, 1)))}


def save(raw, name):
    high, wide = raw.shape[:2]
    image = bpy.data.images.new(name, wide, high)
    image.pixels.foreach_set(raw.ravel())
    image.filepath_raw, image.file_format = os.path.join(OUT, name + ".jpg"), "JPEG"
    image.save()
    bpy.data.images.remove(image)


def sheet(tiles):
    rows = math.ceil(len(tiles) / COLUMNS)
    whole = np.zeros((rows * TILE, COLUMNS * TILE, 4), np.float32)
    whole[..., 3] = 1
    for i, (_, tile) in enumerate(tiles):
        row, column = rows - 1 - i // COLUMNS, i % COLUMNS
        whole[row * TILE:][:TILE, column * TILE:][:, :TILE] = tile
    save(whole, "sheet")
    FOUND["pictures"] = [label for label, _ in tiles]
    keep()
