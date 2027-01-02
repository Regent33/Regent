---
name: 3d-modeling
description: "Build, animate and check 3D models, above all in Blender."
version: 1.0.0
created_by: bundled
pinned: true
tags: [3d, blender, model, animation, rig, material, render, sculpt, game-asset]
---

Use for anything in 3D: a model, a scene, a creature, a product, a room, an
animation, a render, a game asset, a print, or changes to one of these. Written for
Blender through its connector; in Roblox Studio, Godot, Unity, Cinema 4D or Houdini
the order of work and the review are the same, and their own tools do the steps.

What separates good work from a demo: it matches a reference, it holds from every
side and at every frame, and the person sees the change they asked for. None of the
three is known until it was looked at. So the loop below ends with a review, always.

## The order

1. **Know what is wanted.** One line each: what it is, realistic or stylised, still or
   moving, and what it is for (a render, a game, a print, a video). Ask only when the
   answer changes the build and can't be guessed.
2. **Get a reference.** Their picture first. Without one, find two or three photos of
   the real thing (`web_search`, `vision_analyze`) and name them. For something made
   up, take real parts: a dragon is a bat's wing, a monitor lizard's neck, a crocodile's
   hide. Write down the proportions as ratios: head to body, wingspan to length, where
   the joints sit, how many legs. The ratios are the plan.
3. **Look at the file.** `bpy.data.filepath`, `bpy.data.is_dirty`, the objects, the rig,
   the frame range. If the connector stands in another file than the one they mean, say
   so and open the right one, never build in an unsaved scene that isn't yours.
4. **Save a version before you change anything big:** `Name.blend` stays as it is and
   the work goes into `Name v2.blend` beside it, unless they said "this file".
5. **Block out.** Big simple forms with the right proportions, nothing else. Review now:
   a wrong outline can't be repaired with detail.
6. **Form, then surface, then detail.** Secondary forms (muscles, panels, folds), then
   materials, then scales, screws and scratches. Never detail on a form that isn't right.
7. **Rig and animate** only a form that is finished. Check the poses at their extremes.
8. **Light, camera, look.** See `references/light-camera-export.md`.
9. **Review**, fix, review again. Then leave the file ready to be looked at.

Read the reference that the step needs, before the step:

| Step | File |
| --- | --- |
| Any code in Blender 5 (names that changed, how to work through the connector) | `references/blender-python.md` |
| Creatures, objects, buildings, materials that look real | `references/forms-and-surfaces.md` |
| Rigs, loops, flight, walking, fire, smoke, particles | `references/animation.md` |
| Light, camera, render, games, prints, exports | `references/light-camera-export.md` |

## The review

`review_3d` (load it with `load_tools`) opens the saved file in a second Blender
without a window. It gives you one picture: each reference beside the model from the
same side, then the model from all sides, at several frames, its path, and in its real
light. Beside the picture stands what it measured.

- Save, then call it with `file`, `reference` (every picture you have of it, one for each
  side), `before` (the version you started from) and, for a moment that matters, `frames`.
- **`faults` first**, they stand worst first: a part that cuts through another or sank into
  what it stands on, a gap of a few millimetres, a part nobody can see, a jump, a black
  picture, faces that flicker or look inwards. Fix each, or say by its name why it is
  meant: an axle goes through its wheel.
- **`never_touches` and `comes_off` are parts with air around them.** One that should be
  attached has to be fixed: a handle beside its pot, a claw that follows the wrong bone, or
  a bone twice. One that flies or hangs on purpose is fine: a bird, a lamp, sparks. Name it
  as that ("the plane flies") and leave it. "Fix what comes off first" never means to pin
  down something that flies.
- Put the parts of one thing under one parent. Then the review knows that they belong
  together, and a pin that goes through its hinge isn't called a fault.
- A note that a mesh has too many loose pieces means that nobody looked for one that
  floats in there. Look at it closely yourself, or split the mesh.
- `same_outline` is how much of the outline you share with a reference. The very same model
  gets 92 to 98%, and about 80 when it is all ropes and wires. `details` shows head and
  feet beside the same crop of theirs: open it before you work on them.
- Then write down the **three biggest differences** between each reference and the tile
  beside it, biggest first: outline and proportions, then number and place of parts, then
  pose, then colour, then surface. "Looks good" is not a finding.
- Fix those three, save, review again. Stop when no difference would be noticed from
  across a room, or after four rounds, and then say what is still off.
- `outline_changed` under about 10% on every side means that they won't see it. When
  they asked for a visible change, go bolder.
- A model whose tiles you can't see: ask `vision_analyze` about the `picture`, and ask
  for differences to the first tile, not for a description.

Check while you build too: the connector's `look` shows the live scene in a second.

## Before you say that it is done

- The file is saved in the artifacts folder, not in Temp, and it was reviewed after the
  last change.
- You opened `last_look` with `vision_analyze`: the scene's own camera, in its own shape.
  That is what they will see. `light` says how much of it is black or burnt out.
- The final pictures come from `review_3d` with `render`: a still or all frames, without
  the connector and its limit of a minute. Call it again and it goes on where it stopped.
- It opens on the good moment: that frame, the camera's view, and the 3D view on
  `MATERIAL` or `RENDERED`. In `SOLID` nobody sees fire, glow or most materials.
- Nothing is missing: textures packed (`bpy.ops.file.pack_all()`), a camera, light.
- Tell them in two or three sentences what changed that they can see, what isn't right
  yet, and the file's name. Never call something done that the review didn't show.
- If they already have the file open in another window, open the new one for them.
  Their window still shows the old one.
