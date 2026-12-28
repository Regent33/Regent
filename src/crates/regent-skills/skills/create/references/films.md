# A film, not a row of slides

Read this before a launch film, a trailer, an ad or any motion with more than
one scene. The kit makes each scene; this makes them one film.

## Plan it in one table first

Four to seven scenes for 20 seconds, 2 to 4 seconds each. Write them down
before the code:

| From | What it says (one idea) | What you see | What carries into the next |
| --- | --- | --- | --- |
| 0 | Notes are everywhere | notes drift, one headline | the notes fly together |
| 3.5 | Tidepool gathers them | they become the logo | the logo opens like a door |
| 7 | One plan | the page, wide, on a light ground | the camera goes to one row |
| 11 | Do the next thing | that row, large, gets its tick | the tick grows into the logo |
| 15 | Name and line | logo, name, one sentence | |

## Four rules that make the difference

1. **Every cut is carried.** Something from this scene becomes part of the
   next: a card turns into the page, a circle opens until it is the new
   ground, the camera flies into a detail. One plain fade in a film is a
   breath. Two are slides.
2. **The picture changes.** At least once another ground (dark to light, or a
   strong colour) and at least once another distance: wide, then so close that
   one detail fills the frame. One backdrop from start to end looks like a
   screen saver.
3. **Nothing stands still for more than two seconds,** but words do while they
   are read. The camera always drifts a little (a slow push of 3 to 5% over a
   scene), and every 1.5 seconds something small happens: a row arrives, a
   number counts, a tick lands. The last frame may rest.
4. **Depth.** Three layers that move at different speeds: ground, subject,
   something near and soft. Things that are near are larger, blurrier, faster.

## How to build it with the kit

One wrapper per job, because two animations on one element's `transform`
overwrite each other: `.cam` (the camera's push) > `.scene` > the thing itself.

```js
// The camera drifts through scene two.
Regent.animate('#s2 .cam', {transform: ['scale(1)', 'scale(1.045)']}, {at: 3.5, for: 3.5, ease: 'linear'});
// A circle from the logo opens until it is the next scene's ground.
Regent.animate('#door', {clipPath: ['circle(4% at 50% 50%)', 'circle(75% at 50% 50%)']}, {at: 6.7, for: .8, ease: 'inOut'});
// Into the detail: scale round the row, not round the middle.
Regent.animate('#page', {transform: ['none', 'translate(-18%,12%) scale(2.1)']}, {at: 10.4, for: .9, ease: 'inOut'});
```

- Overlap: the next scene starts 0.2 to 0.3 s before the last one has ended.
- Fast in, long settle (`out`). Words rise or clear up; they never bounce.
- Two or three type sizes in the whole film. A headline is six words at most,
  and there for 0.3 s a word, plus half a second.

## Sound

A film without sound is half a film. One bed for the whole length and one short
sound on each cut, with `start_s` equal to the moment the cut lands, and a small
one on the action that matters (the tick, the click). See `clips-and-sound.md`.

## Watch it like somebody else made it

After the first full export:

1. `video_analyze` on the file, and ask for the weak places by their second:
   where does nothing change for two seconds, which cut is a plain fade, does
   the ground ever change, what is cut off, hard to read or left over?
2. Then each cut from close by: `video_analyze` with `from_s` and `to_s` half a
   second before and after it. That is where scraps, jumps and see-through
   layers hide.
3. Fix the three weakest things, not only the broken ones. Export once more and
   look at what you changed.

Say plainly in your answer what you would still improve.
