---
name: create
description: "Make motion, mockups, prototypes. Or AI footage? Ask which."
version: 1.4.0
created_by: bundled
pinned: true
tags: [create, design, motion, mockup, prototype, video, html]
---

Use when the user runs `/create`, or asks for an animated piece, a video
from clips, a screen design, a clickable prototype, a title card or a social
clip. Write it as one web page; Regent previews, checks and exports it (HTML,
PDF, PNG, MP4 H.264 or H.265 up to 4K60, transparent MOV, WebM, GIF).

Load the tools first: `load_tools(["create_project","export_project"])`. Then
make it yourself with them, from the first line to the export, in this same
answer. `code_task` is for software: it doesn't have these tools, and a film
planned as a program never gets made.

## This, or AI footage?

Regent Create animates words, pictures and shapes on this computer: exact text,
easy to change later, nothing to pay. AI footage (`video_generation`) looks
filmed and costs money. If a video request could mean either ("make me a promo
video") and the user didn't say, call `load_tools(["video_generation"])`, then
`video_generation` with `ask_which: true`: a card asks them. Don't ask after
`/create`, or when they named one.

## The three kinds

| Kind | What it is | Sizes it needs | Exports |
| --- | --- | --- | --- |
| `motion` | One timed scene: things move over seconds | width, height, `fps`, `duration_s` | every video format, HTML, PDF (poster page), PNG poster |
| `mockup` | One or more still screens | width, height | PNG per screen, PDF page per screen, HTML |
| `prototype` | Screens that work: links, forms, lists, state | width, height | working HTML in one file, PDF, MP4 walkthrough |

Pick the kind the brief names. If it does not, pick: something that plays
over time is `motion`; static screens are `mockup`; screens a person uses
(clicks, types, chooses) are `prototype`. Say which you picked in one line.

A motion with more than one scene (a launch film, a trailer, an ad) is directed,
not only animated: read `references/films.md` before you write it. Read it for
every vertical film too: a phone covers half of the picture.

## The loop

1. Decide the size. 1920x1080 for a video, 1080x1920 for a vertical clip,
   1080x1080 for a square post, 390x844 for a phone app, 1440x900 for a
   web page. Width and height are even numbers; the long side is at most 3840.
2. Write `html` and `composition` and call `create_project`.
3. Read the result. `blocked` lists addresses the page tried to load that are
   not allowed; fix them. If the call fails, the message names the problem
   (a script error, a bad size, a mockup without screens). Fix exactly that
   and call again with the same `slug`; do not start over. The last good
   version is kept for you.
4. Look with `vision_analyze`, if you can, at `stills` for a motion (nine
   moments in one picture, the second under each) and at `poster` for the
   others. Fix what is wrong: an empty or broken scene, cut-off text, low
   contrast, empty space.
   If `poster` is null, `poster_error` says why this machine could not make
   one (no browser, renders busy). The project is saved; tell the user, and
   do not change the page for it.
5. Read `warnings`, when the result has it: which frames are empty; which
   words of a vertical film lie under a phone app's buttons or are too small,
   in pixels; where a motion stands still or uses one-shot code; which of a
   prototype's controls do nothing or throw (each one was clicked). Fix them
   before exporting.
6. Only then call `export_project`. Do not export before the picture is right.
   A film with sound comes back with `sound`: fix its `faults`, export again.
7. Reply with the project name, its kind and one line on what it shows.
   Outside the Desktop app, also give the path of the preview.

To change a project, call `create_project` again with its `slug`. The
Desktop page keeps every earlier version, so a bold change is safe.

## composition.json

```json
{"kind": "motion", "width": 1920, "height": 1080, "fps": 30, "duration_s": 8}
```

- A motion needs `fps` (1 to 60) and `duration_s` (up to 600).
- `"transparent": true` makes the page background clear (for MOV or WebM
  over other footage). Put `class="clear"` on `<body>` as well.
- `audio: [{"file": "assets/music.mp3", "start_s": 0, "volume": 1}]` mixes a
  soundtrack into video exports, with in-points, fades, loops and ducking.
- `seed` (default 1) seeds the page's `Math.random`.
- You do not write `title`; the tool sets it from the `title` argument.
- Unknown fields are refused.

## The kit (already in every project)

Link both files; they sit next to `index.html` and need no network:

```html
<link rel="stylesheet" href="kit/regent.css">
<script src="kit/regent.js"></script>
```

Styles: `.stage` (one frame, exactly the composition size), `.center`,
`.stack`, `.row`, `.fill`, `.grow`; type `.display`, `.title`, `.body`,
`.caption`; surfaces `.card` and `.pill`; colours `.accent` and `.muted`.
Everything is sized in `vmin`, so one page looks right at any size. Tokens
you can override on `:root`: `--bg`, `--fg`, `--muted`, `--accent`, `--gap`,
`--safe`, `--ease`, `--font`.

Entrances need no script. Put `data-in` on an element and set when it starts
(`--at`) and how long it takes (`--for`):

```html
<h1 class="display" data-in="rise" style="--at:.4s; --for:.8s">Launch day</h1>
```

`data-in` is one of `fade` (the default), `rise`, `drop`, `left`, `right`,
`zoom`, `wipe`, `blur`. An entrance animates from hidden to the element's
own style, so never give a `data-in` element (or its parent) `opacity: 0`.

Script helpers, all in seconds:

- `Regent.animate(target, keyframes, {at, for, ease, stagger, repeat})`
  animates any property. `ease` is `out`, `in`, `inOut`, `back` or `linear`.
  `Regent.animate('.card', {opacity:[0,1], transform:['translateY(40px)','none']}, {at:1, stagger:.12})`
- `Regent.show(target, from, to)` shows an element only between two moments:
  cut between scenes with it. The cut is hard. A fourth number fades in and out
  over so many seconds, through the background.
- `Regent.split('h1', 'word')` wraps each word (or `'char'`) and returns the
  spans, ready for `animate` with a `stagger`.
- `Regent.count('#n', 0, 1200, {at:1, for:2})` counts a number up.
- `Regent.at(2.5, fn)` runs `fn` once at 2.5 s. It is not undone when the
  preview is scrubbed backward, so prefer `animate` and `show`.

## Timing: how a motion stays exact

The page runs on a virtual clock: the renderer moves it to each frame's
exact moment and takes a picture. So:

- Animate with CSS `@keyframes` and `animation-delay`, `element.animate`
  (the Web Animations API) and the kit: they follow the clock forward and
  back. A `setTimeout` that sets a style, or a run-once flag, happens once
  and is not undone when the preview seeks back; `create_project` warns.
- `performance.now()`, `Date.now()` and `new Date()` all return the virtual
  time, so a `requestAnimationFrame` loop that reads them is exact.
- Do not wait on the real world: no `fetch` of live data, no random delays.
  `Math.random` is seeded, so it draws the same numbers in every render.
- Prefer the kit. Any library works if you build it paused and register a
  function that takes seconds: `window.__regentTimelines = [t => anim.seek(t * 1000)]`.
- A `<video>` is seeked for you (`data-from`, `data-rate`); keep it `muted`.
  Sound comes from `audio` or `window.__regentSound`, never the page playing.
- Put everything the first frame needs in the HTML. A scene that is blank at
  0 s is a blank poster and a black first frame.

## Screens (mockup and prototype)

Each screen is a `<section data-screen="Name">`, exactly the composition
size, with a short plain name (it becomes the PNG file name and the PDF page).
A mockup needs at least one. Do not use `position: fixed` for a screen.

A prototype works like the real thing, short of a server. Links between
screens are plain anchors; give each section an `id` (the jump is instant, no
smooth scrolling):

```html
<section data-screen="Home" id="home"><a href="#pricing">See pricing</a></section>
<section data-screen="Pricing" id="pricing"><a href="#home">Back</a></section>
```

Everything else is your own script: one `state` object, one `draw()` that
writes the page from it, and events that change the state. In a prototype
timers, transitions and today's date are real, forms submit, and `localStorage`
keeps things while the page is open. So build what the brief is about: the cart
adds up, the form checks what was typed and says what is wrong, the filter
filters, the task can be ticked and undone. For a full example with tabs, a
checked form, a list, a dialog and a message, read
`references/prototypes.md` before you write one.

- **Every control does what it says.** No button for show: leave it out, or
  let it open a short honest screen ("Not part of this prototype").
- **Every state is designed:** empty, filled, wrong input, loading (0.4 to
  0.8 s), done. Start with believable example data the person can change.
- **It works by keyboard:** real `<button>`, `<a>`, `<label>` and `<input>`,
  a visible focus ring, Escape closes a dialog.
- No `alert()`, `confirm()` or `prompt()`: they do not open in the preview.
  No sign-in or payment that asks for real details.

The MP4 walkthrough shows the screens as they first look, in order, two
seconds each, so put them in the order a person would see them. To share a
prototype, export `html`: one file that works offline in any browser.

## Network and files

The page may load only its own folder, `data:` and `blob:` addresses, and
files from `cdnjs.cloudflare.com`, `cdn.jsdelivr.net`, `unpkg.com`,
`fonts.googleapis.com` and `fonts.gstatic.com`. Everything else is blocked
and listed in `blocked`. The kit's face is Archivo, shipped with it; load a
web font only if the design needs one. The HTML export inlines these files,
so the exported page works offline.

Files the user has (clips, music, pictures) go in `assets` as
`{path: "assets/clip.mp4", from: "<their path>"}`: Regent copies them. Small
files you make go as `{path, base64}`, under 50 MB in all. Use relative paths
in the HTML, never `..` or an absolute path. Draw logos and icons as inline
SVG; do not invent image files.

## Clips, sound, cut-outs and libraries

For clips, music, sound effects, a cut-out person, three.js or Lottie, first
read `skill_view` (`name: "create"`, `path: "references/clips-and-sound.md"`)
and `references/libraries-and-recipes.md` (lower thirds, captions). For
clips, sound and exports outside the page (trim, stabilise, green screen,
ducking, loudness, GIF, hardware encoders), load the `ffmpeg` skill; prefer
`edit_video` first.

## Design rules

- **Type.** Four sizes are enough: display, title, body, caption. Keep body
  text at least 2.4% of the short side (about 26 px on 1080). One typeface
  family; weight and size make the hierarchy.
- **Contrast.** Text on its background at least 4.5:1 (3:1 for very large
  text). Check light text on a photo or gradient; add a scrim if unsure.
- **Space.** Keep text inside `--safe` of every edge (about 6% of the short
  side) so nothing is cut by a TV. A vertical film needs far more: class
  `for-phone` on each scene. Align to one grid; do not scatter.
- **Colour.** One accent colour, used for the one thing that matters. A dark
  or a light page, not a rainbow.
- **Motion.** Entrances 0.5 to 0.9 s with the `out` ease; exits are shorter
  than entrances. Stagger a group by 0.08 to 0.15 s. Hold the key message
  still for at least 1.5 s before the end. Do not move everything at once.
- **Words.** Real words about the user's subject. No lorem ipsum, no
  "Your text here", no placeholder numbers that look real. If you lack a
  fact, leave it out or ask.
- **Craft.** No default browser look: no bare `<button>`, no blue underlined
  links, no stretched images. Round numbers once, consistently.

## Pitfalls

- A mockup or prototype has no fps or duration; adding them is an error.
- A motion whose `duration_s` times `fps` is under one frame is refused.
- A page that throws, even after a second, fails `create_project`. The error
  text is the page's own; read it before changing things.
- `export_project` with `preset: "preview"` gives a small MP4 of the whole
  film (1280 px, few frames a second) to look at, not the final export. A
  mockup has no video.
- Pictures a 3D program rendered (`0001.png`, `0002.png`...) become a clip with
  `edit_video`: the folder as its input, `{"op":"fps","fps":24}` first.
- Check: a `poster` path, an empty `blocked`, and no `warnings`.
