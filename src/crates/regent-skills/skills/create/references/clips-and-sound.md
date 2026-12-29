# Clips, sound and cut-outs

## Bring files in by path

`create_project` assets take `{path, from}` as well as `{path, base64}`.
`from` is any file `read_file` may read (up to 2 GB); Regent copies it, so
never read a clip into base64 yourself.

- A video becomes an all-intra proxy at the composition's fps, so every
  frame seeks exactly. Name it `assets/<name>.mp4`; name it `.webm` when the
  clip is transparent (an mp4 name for a transparent clip is refused). The
  result's `imported` gives each proxy's `fps` and `frames`.
- Pictures and sound files are copied as they are.
- `from: "sound:<id>"` brings a sound from the Regent pack (below).

## Clips on the clock

```html
<video src="assets/interview.mp4" data-from="12.5" data-rate="1" muted></video>
```

A `<video>` is seeked for you each frame: `data-from` is the in-point in
seconds, `data-rate` the speed (0.25 to 4). Show it only between two moments
with `Regent.show`, crop it with `object-fit` or `clip-path`, and lay any
element over it. Keep it `muted`: page sound is never captured. To hear a
clip, name its file in `audio` with the same moment (`start_s`) and the same
in-point (`from_s`) as its `<video>`.

## The soundtrack (`audio` in composition.json)

```json
"audio": [
  {"file": "assets/interview.mp4", "start_s": 0, "from_s": 12.5, "to_s": 30},
  {"file": "assets/bed.mp3", "loop": true, "duck": true, "volume": 0.6, "fade_out_s": 2},
  {"file": "assets/whoosh.ogg", "start_s": 4.2}
]
```

`from_s`/`to_s` pick the part of the file, `fade_in_s`/`fade_out_s` fade it
on its own span, `loop` repeats it to the end (not with `to_s`), `duck` dips
it under the other tracks (music under speech). The master is levelled to
-14 LUFS once. Preview plays the files plainly; exports mix them.

## Sound effects

1. `find_sounds {query: "whoosh"}` lists `{id, tags, seconds}` from the
   Regent CC0 pack. If it says the pack is not installed, `setup_sounds`
   installs it (the user approves first); if it says the pack is not
   published, use the user's own files.
2. Copy the exact id returned by `find_sounds` into the asset's `from` field
   as `sound:<id>`. Use a path such as `assets/whoosh.ogg` and list the effect
   in `audio` at its cue. When updating the project send only new assets.

Sound made in the page, rendered offline (repeats exactly, up to 120 s):

```js
window.__regentSound = async () => {
  const c = new OfflineAudioContext(2, 48000 * 3, 48000);
  const o = c.createOscillator(); o.frequency.value = 220;
  const g = c.createGain(); g.gain.setValueAtTime(0.4, 0);
  g.gain.exponentialRampToValueAtTime(0.001, 1.5);
  o.connect(g).connect(c.destination); o.start(0); o.stop(1.5);
  return c.startRendering();
};
```

The export runs this on a virtual clock. Avoid timers such as `setTimeout`,
which never advance here. The preview does not play page-generated sound.
It must return an `AudioBuffer`; one that throws, takes over 60 s or is
longer than 120 s fails the export before any frame.

## Cut-outs and long footage (`edit_video`)

- A green or blue screen: `chroma_key {color: "#00ff00"}` first; it is fast
  and exact. A locked-off shot: `background_key`.
- Allow about 0.3 s per frame for local matting on the benchmark machine.
  Trim long footage first.
- Anything else: `matte {keep: "subject"}` (transparent background) or
  `{keep: "background"}` (transparent person), on a local model that
  `setup_matting` installs once (the user approves). Both write `mov` or
  `webm`; on a locked-off shot `{keep: "background", clean_plate: true}`
  fills the removed person and may be an mp4. Then bring the result in with
  `from` (named `.webm`) and lay it over a motion background.
- Cut long footage down first: `trim`, `concat` with `ranges` and a
  `transition`, `color`, `loudnorm`. For clips, sound and exports outside the
  page (trim, stabilise, green screen, ducking, loudness, GIF, hardware
  encoders), load the `ffmpeg` skill; prefer `edit_video` first.
