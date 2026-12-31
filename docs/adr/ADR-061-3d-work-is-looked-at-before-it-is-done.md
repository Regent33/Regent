# ADR-061: 3D work is looked at before it is called done

**Status:** accepted (the owner, 31 December 2026: "Train Regent to be production level great at 3D work")

## Context

On one day Regent worked eight jobs on a dragon in Blender. The log shows where the time went:

| What he said | What was true |
| --- | --- |
| The scales, jaw and shoulders are refined | The outline had changed by 2 percent, and the owner saw no difference |
| A bright fire at frame 88 | The file opened in Solid view at frame 76, where no fire can be seen |
| The animation is verified | The claws left the toes in flight |
| The test copy is ready | It lay in the Temp folder, which his own chat may not open |
| Four legs, green | The reference showed two legs, dark brown |

Every report was written without a picture of the result beside the reference. Blender also crashed twice before
anything was saved.

## Decision

**A tool that looks: `review_3d`.** It opens a saved `.blend` in a second Blender without a window and answers with one
picture and a list:

- the picture: the reference first, then the model from four sides and a corner, at several frames, and in its real light;
- the list: parts that touch nothing at some frames, frames the camera misses, how much the outline changed against the
  file it was made from, missing textures, camera or light, and a file that opens in Solid view.

Regent's own two scripts do this, so no code of the model runs and nobody is asked. The file goes through the same folder
rules as every other file. Scripts inside the file don't run (`--disable-autoexec`), nor do the owner's add-ons
(`--factory-startup`). A crash there leaves the owner's Blender alone. One review runs at a time, because several at once
took the graphics driver down.

**A skill that says how: `3d-modeling`.** The order of work from reference to report, and four guides: Blender 5's Python,
forms and materials, movement, and light with export. Every command in it was run in Blender 5.3. The tool that builds in
Blender names both, so any model finds them.

**A connector's reply may be 8 MiB.** Blender's own picture of the scene was refused at 1 MiB, twice.

## Consequences

- It needs Blender on the computer and takes 15 to 90 seconds. Without Blender the tool says so.
- The judgement stays with the model. It sees the reference and the result in one picture, which is what was missing.
- Pieces are compared by distance, 1.2 percent of the model's size. A gap smaller than that isn't found.
- Real smoke and fire can crash Blender while it renders. That picture comes last, so the others are there already.
- Roblox Studio, Godot, Unity, Cinema 4D and Houdini have the skill and their own ways to look, not this tool.
