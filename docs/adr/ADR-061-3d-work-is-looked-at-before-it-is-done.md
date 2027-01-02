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
- Parts are compared by distance, 1 percent of their own size. Less than half a millimetre counts as touching.
- Real smoke and fire can crash Blender while it renders. That picture comes last, so the others are there already.
- Roblox Studio, Godot, Unity, Cinema 4D and Houdini have the skill and their own ways to look, not this tool.

## Added on 2 January 2027

A strict test with planted faults showed that the review found none of them: a paper plane sunk into a desk, a handle three
millimetres off its pot, a handle straight through it. It did complain about a plane that flew.

- **It measures faults now** and lists them, the worst first: gaps, parts that cut through each other or sank into what they
  stand on, parts nobody can see, faces that flicker or look inwards, a scale that isn't applied, jumps, flying through
  something, a black or burnt-out picture.
- **What flies is the model's to judge.** The tool says what has air around it and how far it is from the rest. Whether that
  is right, geometry can't tell.
- **What belongs together is known by its parent or its rig.** Real models have hundreds of pins and boards that cross. Parts
  of one thing that go through each other are a note, and inside one mesh nothing is said about it at all.
- **Each reference gets a camera of its own,** found by comparing outlines: direction and distance. That needs a background
  that the thing stands out from.
- **It renders too** (`render`), because a call through the connector ends after a minute and runs in the owner's own Blender.
