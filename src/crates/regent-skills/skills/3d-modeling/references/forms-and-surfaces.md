# Forms and surfaces that hold up

## Which way to build

| What | How |
| --- | --- |
| A creature, a body, a tree | A skeleton of vertices with the **Skin** modifier, half of it with **Mirror** and clipping, then **Subdivision**. Set each vertex's radius from the reference. Then `new_from_object`, a voxel **Remesh**, and sculpt the forms by moving vertices |
| Machines, products, furniture | Boxes and cylinders in real sizes, **Boolean** for cuts (solver `EXACT`), then **Bevel** by angle, 2 or 3 segments, hardened normals. No edge in the world is perfectly sharp |
| Cloth, wings, sails | A grid between the spars with the same number of points on each, a little sag, **Solidify** for thickness. The membrane shares its border points with the spar, so nothing gapes |
| Many of one thing: scales, leaves, bricks | One good piece, scattered with geometry nodes or as linked copies. Vary size, turn and tint by a few percent. Bigger where the body is broad, smaller at the joints and the face |
| Terrain | A dense grid moved by three noises of different size, the biggest strongest |

Real units: 1 is one metre. A door is 2.0 high, a chair's seat 0.45. Light, depth of field
and physics are all wrong at the wrong size.

## A creature that could live

- Bones first. Mark skull, spine, shoulder, elbow, wrist, hip, knee, ankle, and check them
  against the reference before there is any flesh.
- Weight reads as mass over the feet. The chest is deep, the waist narrow, the neck enters
  the shoulders, not the head. Feet stand *on* the floor, not in it and not above it.
- Count limbs. A wyvern has two legs and walks on its wings; a dragon has four and wings.
- Everything grows out of something: horns, claws and teeth start inside the flesh, with a
  thicker base and a ring of skin. A cone that touches the surface looks glued on.
- The head is what people look at. Give it a third of the time: brow over the eye, the eye
  set into a socket with lids, nostril, gum line, uneven teeth.
- Break the symmetry at the end: turn the head, shift the weight, one scar.

## Materials

- Start from the Principled shader and measured values: skin roughness 0.4 to 0.6 with a
  little `Subsurface Weight`; plastic 0.3 to 0.5; brushed metal `Metallic` 1 and roughness
  0.25 to 0.4; raw wood 0.6 to 0.8; glass `Transmission Weight` 1, roughness 0.
- No surface has one value. Drive colour *and* roughness with noise at two sizes: one as big
  as the part, one as small as a hand. Darken creases and lighten edges (pointiness, or
  ambient occlusion).
- Base colours lie between 0.03 and 0.8. Pure black and pure white look like plastic.
- Large detail is geometry, middle detail is displacement, fine detail is a bump of low
  strength. A strong bump on a smooth form looks like foil.
- Wings and ears let light through: thin geometry, `Subsurface Weight` or a translucent mix,
  darker veins.
- Texture coordinates: `Object` for solid things, UV for pictures. Look for stretching at the
  joints.
