# Sound

Try `edit_video` first: `audio_replace`, `audio_mix` (with `duck`), `mute` and
`audio_fade` cover the plain cases, and `loudnorm` reaches its target with one
gain, holds the peaks and says what it measured. These recipes are for the rest. Every command reads local files
only (`-protocol_whitelist file` before each `-i`), refuses to overwrite
(`-n`), and writes a new file in `OUT/`.

When only the sound changes, `-c:v copy` keeps the picture untouched and the
run fast.

## Take the sound out

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -vn -c:a copy "OUT/in-sound.m4a"
```

`-c:a copy` keeps the codec, so the container must hold it: AAC in `.m4a`,
Opus in `.opus`, MP3 in `.mp3`. For editing or transcription, decode to WAV
instead: `-vn -c:a pcm_s16le "OUT/in.wav"`; for a speech model, mono 16 kHz:
`-vn -ac 1 -ar 16000 -c:a pcm_s16le "OUT/in-16k.wav"`.

## Replace the soundtrack

Takes the picture from the video and the sound from the song, for exactly the
video's length (`-t`, from the probe):

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "video.mp4" -protocol_whitelist file -i "song.mp3" -map 0:v:0 -map 1:a:0 -t 30 -c:v copy -af "afade=t=out:st=27:d=3" -c:a aac -b:a 192k -movflags +faststart "OUT/video-song.mp4"
```

The fade-out starts at the length minus the fade. A song shorter than the video
loops with `-stream_loop -1` before its `-protocol_whitelist file -i`.

## Mix music under the sound

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "video.mp4" -protocol_whitelist file -i "music.mp3" -filter_complex "[1:a]volume=0.25[m];[0:a][m]amix=inputs=2:duration=first:dropout_transition=0:normalize=0[a]" -map 0:v -map "[a]" -c:v copy -c:a aac -b:a 192k -movflags +faststart "OUT/video-mixed.mp4"
```

- `duration=first`: as long as the video's own sound.
- `normalize=0` keeps every input at the level you set. Without it, amix turns
  each input down to make room, and the voice drops too.
- Loud inputs added together can clip: end the chain with
  `alimiter=limit=0.95`, or run a loudness pass afterwards.
- A video with no sound stream has no `[0:a]`: use the replace recipe.
- Levels: `volume=0.25` is about -12 dB; `volume=-6dB` also works.

## Ducking: music dips while someone speaks

The voice drives a compressor on the music, so the music drops under speech and
comes back in the pauses:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "talk.mp4" -protocol_whitelist file -i "music.mp3" -filter_complex "[0:a]aformat=sample_rates=48000:channel_layouts=stereo,asplit=2[voice][key];[1:a]aformat=sample_rates=48000:channel_layouts=stereo,volume=0.5[music];[music][key]sidechaincompress=threshold=0.03:ratio=8:attack=20:release=500[ducked];[voice][ducked]amix=inputs=2:duration=first:dropout_transition=0:normalize=0[a]" -map 0:v -map "[a]" -c:v copy -c:a aac -b:a 192k -movflags +faststart "OUT/talk-ducked.mp4"
```

| Setting | What it does | Try |
| --- | --- | --- |
| `threshold` | how loud the voice must be before the music dips (0 to 1); lower reacts to quieter speech | 0.02 to 0.1 |
| `ratio` | how deep the dip goes | 4 to 10 |
| `attack` | milliseconds to dip | 10 to 50 |
| `release` | milliseconds to come back; too short pumps | 300 to 800 |

The first input of `sidechaincompress` is what gets turned down; the second is
what it listens to.

## Fades and level

- In and out: `-af "afade=t=in:st=0:d=1.5,afade=t=out:st=28:d=2"` (out starts
  at length minus the fade).
- With the picture: `-vf "fade=t=in:st=0:d=1,fade=t=out:st=29:d=1"`.
- Louder or quieter: `volume=1.5`, `volume=-3dB`.
- Rumble and hum off a voice: `highpass=f=80`. Light hiss removal:
  `afftdn=nf=-25`.

## Loudness to a target

Platforms play everything at about the same loudness, so a mix that is too
quiet sounds weak and one that is too loud is turned down and squashed. Aim for
-14 LUFS with true peaks at or under -1.5 dBFS for the web (other targets in
`probe-and-check.md`).

**One pass**, quick, for short speech clips. It rides the level as it goes, so
music under a voice swells and sinks: never for a mix.

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -c:v copy -af "loudnorm=I=-14:TP=-1.5:LRA=11" -ar 48000 -c:a aac -b:a 192k -movflags +faststart "OUT/in-loud.mp4"
```

**Two passes**, exact, and the sound keeps its dynamics. Pass one only
measures:

```
ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "in.mp4" -map 0:a:0 -af "loudnorm=I=-14:TP=-1.5:LRA=11:print_format=json" -f null -
```

The end of the output is a JSON block. Copy five numbers from it into pass two:
`input_i` to `measured_I`, `input_tp` to `measured_TP`, `input_lra` to
`measured_LRA`, `input_thresh` to `measured_thresh`, `target_offset` to
`offset`:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -map 0:v? -map 0:a:0 -c:v copy -af "loudnorm=I=-14:TP=-1.5:LRA=11:measured_I=-21.3:measured_TP=-4.2:measured_LRA=6.1:measured_thresh=-31.8:offset=0.4:linear=true" -ar 48000 -c:a aac -b:a 192k -movflags +faststart "OUT/in-14lufs.mp4"
```

- `loudnorm` works at 192 kHz inside; `-ar 48000` brings the output back to a
  normal rate. Leave it out and the file comes out at 192 kHz.
- If the sound's range is too wide for `linear=true`, loudnorm falls back to
  its dynamic mode on its own; the result still lands near the target.
- Check the output with `ebur128` (`probe-and-check.md`): `I:` within 1 LU of
  -14.
- Normalise once, at the end, on the finished mix. Sound bound for a Create
  project is not normalised first: Create masters its own mix.

## Remove silences

**Sound only** (a voice-over, a podcast). Trims the silence at the start, then
shortens every pause over 0.6 s, leaving 0.2 s of it so words do not run
together:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "voice.wav" -af "silenceremove=start_periods=1:start_threshold=-45dB:stop_periods=-1:stop_duration=0.6:stop_threshold=-45dB:stop_silence=0.2" "OUT/voice-tight.wav"
```

Try it on a minute first and listen (or re-run `silencedetect`): a threshold
too high eats quiet words; too low leaves the pauses in.

**Sound with picture** (a talking-head video). Cutting the sound alone would
break the sync, so cut both, in two steps.

1. Find the silences:

   ```
   ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "talk.mp4" -map 0:a:0 -af silencedetect=noise=-35dB:d=0.6 -f null -
   ```

   It prints pairs: `silence_start: 12.48` then
   `silence_end: 14.02 | silence_duration: 1.54`.
2. Keep 0.15 s of each pause at both ends so no word is clipped: from that pair,
   remove 12.63 to 13.87. Then remove every span at once with the
   `select`/`aselect` recipe in `cut-and-join.md`:
   `not(between(t,12.63,13.87)+between(t,40.10,41.62)+...)`.

Windows' `cmd` takes at most about 8,000 characters in one command. For many
spans, write the whole graph to `OUT/cuts.txt` with `write_file` and pass it
with `-/filter_complex "OUT/cuts.txt"` (ffmpeg 7 and later) in place of
`-vf`/`-af`, using `[0:v]...[v];[0:a]...[a]` with `-map "[v]" -map "[a]"`.
