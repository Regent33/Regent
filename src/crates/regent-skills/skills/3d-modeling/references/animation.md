# Rigs and movement

## A rig that doesn't tear

- Name bones by side, `.L` and `.R`. Parent the mesh with automatic weights, then count the
  vertices without a group. There must be none.
- **Hard parts follow one bone only.** Claws, teeth, horns, eyes and armour are parented to
  the bone (`parent_type = "BONE"`), or have all their weight on it. Never both, and never an
  armature modifier on top of a bone parent: they move twice, and in a deep pose they float
  away from the toe.
- Test the extremes before you animate: each joint at its limit, wings up and down, jaw open.
  Look at the joints from the side that bends in.
- Feet that stand: IK with a target on the floor. Body and wings: forward rotation.

## Timing (at 24 frames a second)

- Nothing starts at once. A gesture is: getting ready against the direction, the move, past the
  goal, settling. The body leads, limbs follow after 2 to 4 frames, tail and ears after 4 to 8.
- Heavy things are slow: a horse's step 12 frames, an elephant's 24. A sparrow beats its wings
  in 2 frames, an eagle in 10, a dragon with a 15 metre span in 24 to 36.
- **Wing beat:** down takes longer than up and carries the weight. The body rises on the
  downstroke and sinks on the upstroke. On the way up the wrist folds and the tips trail; on
  the way down the wing is spread and the membrane bows upwards.
- **Walk:** contact, down, passing, up. A planted foot doesn't slide: measure it on two frames.
- **Loop:** first and last key alike, a `CYCLES` modifier, and the scene ends one frame before
  the repeat. Step over the seam and look.
- Curves ease in and out (`BEZIER`), except for mechanical things and a ball in the air.
- A camera with one slow move is better than none, and much better than three.
- Read `motion` in the review. A plane flies with its nose: when the nose lies on -Y and the
  line says that its +X side goes first, it flies sideways. "Doesn't turn to where it goes" is
  right for a ball and wrong for a bird. "From the last frame back to the first" is about one
  step long in a loop.
- `faults` names jumps and what the thing flies through, with the frames. Go to those frames,
  correct the key that is wrong, and look at the tile of its path.

## Fire, smoke, sparks

- Fire that has to be seen: a mesh or curve flame with `Emission Strength` 5 to 30, yellow-white
  at the source, orange outside, dark red where it ends, with a moving noise. Renders in seconds
  and never crashes. Add sparks as small emissive pieces that fly on arcs and cool down.
- **It lights its surroundings:** an area or point light at the source, orange, with the energy
  keyed to the flame. Without that light fire looks pasted in.
- Glow is the Glare node in the compositor, not the material.
- Real volumes (Principled Volume, Mantaflow) are heavy and take Blender down on small graphics
  cards. Only when they asked for a simulation, on a copy, at resolution 64 first, baked to
  a folder in the project.
- Fire starts after the jaw opens (3 to 5 frames), pushes the head back, and dies out in
  tatters. Its light goes last.
- In the 3D view's `SOLID` mode there is no fire. Leave the file on `RENDERED`, at the frame
  where it burns.
