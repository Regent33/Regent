# A film, not a row of slides

Read this before a launch film, a trailer, an ad or any motion with more than
one scene. The kit makes each scene; this makes them one film.

## Plan it in one table first

Four to seven scenes for 20 seconds, 2 to 4 seconds each, one idea in each.
What makes somebody stay comes within the first 2 seconds: the question, the
result or the surprise, never a logo. Write them down before the code:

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

- `Regent.show('#s2', 3.5, 7)` cuts hard, with no frame of background between.
- A carried cut overlaps: the next scene starts 0.2 to 0.3 s before the last one
  has ended. To dissolve, keep this scene a little longer and fade the next one in
  over it, with no end of its own: `show('#s1', 0, 3.8); show('#s2', 3.5, undefined, .3)`.
- Fast in, long settle (`out`). Words rise or clear up; they never bounce.
- Two or three type sizes in the whole film. A headline is six words at most,
  and there for 0.3 s a word, plus half a second.

## On a phone (every vertical film)

TikTok, Reels and Shorts lay their own buttons and captions over the picture, and
it is held at arm's length. `create_project` measures the words and warns:

- **No words in the top 14%, the bottom 35% and 6% at each side.** On 1080x1920
  they go between 269 and 1248 down, 65 and 1015 across. The picture itself fills
  everything. `<section class="fill for-phone">` has these margins.
- **Letters of 55 px or more** on a film 1080 wide, captions too. Inside
  `for-phone` the kit's `.body` and `.caption` are 56 px.
- **Time to read:** children read 17 characters a second, adults about 20. A line
  has 42 characters at most, a caption two lines. At 56 px about 38 fit in one.
- A word that is only decoration gets `aria-hidden="true"`, and isn't measured.

## Sound

A film without sound is half a film. One bed for the whole length and one short
sound on each cut, with `start_s` equal to the moment the cut lands, and a small
one on the action that matters (the tick, the click).

**Cut on the beat.** Choose the tempo first and count scenes in beats: at 120 a
minute a beat is 0.5 s, a bar of four is 2 s, and the scenes of a 12 s film start
at beats 0, 4, 8, 14 and 20. Write every time as `beats * beat`, never by hand. A
bed with a tempo, made in the page and free: `clips-and-sound.md`.

## Watch it like somebody else made it

After the first full export:

1. Read `sound` in the result: `lufs` near -14, `peak_db` under -1, no `silences`
   you didn't mean, and for each cut `sound_off_s`, how late its sound starts.
   Over 0.08 is seen. `faults` names the worst first.
2. `video_analyze` on the file, and ask for the weak places by their second:
   where does nothing change for two seconds, which cut is a plain fade, does
   the ground ever change, what is cut off, hard to read or left over?
3. Then each cut from close by: `video_analyze` with `from_s` and `to_s` half a
   second before and after it. That is where scraps, jumps and see-through
   layers hide.
4. Fix the three weakest things, not only the broken ones. Export once more and
   look at what you changed.

Say plainly in your answer what you would still improve.
