# Cut, join and time

Try `edit_video` first: `trim`, `cut`, `concat`, `speed` and `fps` do most of
this, frame-exact. These recipes are for what it lacks. Every command reads
local files only (`-protocol_whitelist file` before each `-i`), refuses to
overwrite (`-n`), and writes a new file in `OUT/`, the `video` folder of the
session's artifacts folder.

The re-encoding recipes end with the web encode:
`-c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart`.
Swap it for another export from `export.md` when the target differs.

## Trim fast, without re-encoding

Keeps 8 s from 12 s on. Nothing is re-encoded, so it takes a second and loses
no quality.

```
ffmpeg -hide_banner -nostdin -n -ss 12 -protocol_whitelist file -i "in.mp4" -t 8 -c copy -avoid_negative_ts make_zero "OUT/in-12s.mp4"
```

The catch: a copied cut can begin only on a key frame, so the clip may start a
little before 12 s (up to one key-frame gap, often 1 to 5 s). Fine for a rough
cut or for splitting a long recording. List the key frames
(`probe-and-check.md`) and start on one to make it land.

## Trim exact, re-encoding

```
ffmpeg -hide_banner -nostdin -n -ss 12 -protocol_whitelist file -i "in.mp4" -t 8 -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/in-12s-exact.mp4"
```

When re-encoding, `-ss` before `-i` is still exact: ffmpeg decodes from the key
frame before 12 s and drops the frames ahead of it. `-t` is a length; `-to`
would be an end time.

## Remove spans from the middle

Removes 10 to 15 s and 40 to 42 s, sound with picture:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -vf "select='not(between(t,10,15)+between(t,40,42))',setpts=N/FRAME_RATE/TB" -af "aselect='not(between(t,10,15)+between(t,40,42))',asetpts=N/SR/TB" -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/in-cut.mp4"
```

`setpts=N/FRAME_RATE/TB` closes the gaps and needs a constant frame rate:
conform a phone clip with `fps=30` first (put it before `select`). Times are
those of the input, so list every span in one command.

## Join clips: two ways

| | Concat list (demuxer) | Concat filter |
| --- | --- | --- |
| When | same codec, size, frame rate and sound format: one camera, or parts cut from one file | anything else: other cameras, screen recordings, renders |
| Speed | a copy, seconds | a full re-encode |
| If misused | glitches, wrong length, or a refusal | none: every input is made alike first |

### The list

Write `OUT/join.txt` with `write_file`, one line per clip, in order, using
only paths you checked:

```
file 'D:/footage/part1.mp4'
file 'D:/footage/part2.mp4'
```

Use forward slashes. A `'` inside a name is written `'\''`.

```
ffmpeg -hide_banner -nostdin -n -f concat -safe 0 -protocol_whitelist file -i "OUT/join.txt" -c copy "OUT/joined.mp4"
```

`-safe 0` allows full paths in the list; the whitelist still keeps every entry a
local file.

### The filter

Each input is scaled into 1920x1080 (bars where its shape differs), given square
pixels, 30 fps and 48 kHz stereo, then joined. Pairs go in order: clip 1's
picture and sound, then clip 2's.

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "a.mp4" -protocol_whitelist file -i "b.mov" -filter_complex "[0:v]scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30,format=yuv420p[v0];[1:v]scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30,format=yuv420p[v1];[0:a]aresample=48000,aformat=channel_layouts=stereo[a0];[1:a]aresample=48000,aformat=channel_layouts=stereo[a1];[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]" -map "[v]" -map "[a]" -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/joined.mp4"
```

A clip with no sound still needs an audio pad: give it silence of its own
length in place of its `[1:a]...` chain:
`anullsrc=r=48000:cl=stereo,atrim=duration=6.5[a1]`.

To fill the frame instead of adding bars, use the crop version from
`picture.md`.

## Transitions: xfade and acrossfade

Both clips must already match in size, pixel shape and frame rate (use the
filter chain above). `offset` is when the transition starts, on the first
clip's clock: its length minus the transition's.

`a.mp4` is 8 s long; a 1 s fade into `b.mp4` starts at 7:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "a.mp4" -protocol_whitelist file -i "b.mp4" -filter_complex "[0:v]fps=30,format=yuv420p,settb=AVTB[va];[1:v]fps=30,format=yuv420p,settb=AVTB[vb];[va][vb]xfade=transition=fade:duration=1:offset=7[v];[0:a][1:a]acrossfade=d=1[a]" -map "[v]" -map "[a]" -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/a-to-b.mp4"
```

The result lasts 8 + length of b - 1. `settb=AVTB` gives both the same time
base; without it xfade can refuse to start.

More clips: chain them. Offset n = (lengths of the first n clips) - n x the
transition. Clips of 8, 6 and 10 s with 1 s fades: offsets 7 and 12.

```
[va][vb]xfade=transition=fade:duration=1:offset=7[vab];[vab][vc]xfade=transition=wipeleft:duration=1:offset=12[v];[0:a][1:a]acrossfade=d=1[aab];[aab][2:a]acrossfade=d=1[a]
```

Transition names include `fade`, `fadeblack`, `fadewhite`, `dissolve`,
`wipeleft`, `wiperight`, `slideleft`, `slideright`, `circleopen`,
`circleclose`, `radial`, `pixelize` and `zoomin`. A transition must be shorter
than both clips it joins.

Fade one clip in from black and out to black (8 s clip, half a second each):
`-vf "fade=t=in:st=0:d=0.5,fade=t=out:st=7.5:d=0.5" -af "afade=t=in:st=0:d=0.5,afade=t=out:st=7.5:d=0.5"`.

## Speed

| Want | Picture | Sound |
| --- | --- | --- |
| 2x faster | `setpts=PTS/2` | `atempo=2` |
| half speed | `setpts=PTS*2` | `atempo=0.5` |
| 4x faster | `setpts=PTS/4` | `atempo=2,atempo=2` |
| quarter speed | `setpts=PTS*4` | `atempo=0.5,atempo=0.5` |
| 3x faster | `setpts=PTS/3` | `atempo=2,atempo=1.5` |

Keep each `atempo` between 0.5 and 2 and chain them; their product is the
factor. `atempo` keeps the pitch.

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -vf "setpts=PTS/2" -af "atempo=2" -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/in-2x.mp4"
```

A silent timelapse, 10x: `-vf "setpts=PTS/10,fps=30" -an`. The `fps` drops the
extra frames, so the encode stays light.

Smooth slow motion from ordinary footage (slow to compute; try 3 s first):
`-vf "setpts=PTS*2,minterpolate=fps=30:mi_mode=mci"`.

High-frame-rate footage as slow motion: a 120 fps clip played at 30 is 4x
slower, with every frame kept: `-vf "setpts=PTS*4,fps=30" -an`.

### A speed ramp: one part faster

Plays 0 to 5 s normally, 5 to 15 s at 4x, then the rest normally:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -filter_complex "[0:v]split=3[v1][v2][v3];[0:a]asplit=3[a1][a2][a3];[v1]trim=0:5,setpts=PTS-STARTPTS[p1];[v2]trim=5:15,setpts=(PTS-STARTPTS)/4[p2];[v3]trim=start=15,setpts=PTS-STARTPTS[p3];[a1]atrim=0:5,asetpts=PTS-STARTPTS[s1];[a2]atrim=5:15,asetpts=PTS-STARTPTS,atempo=2,atempo=2[s2];[a3]atrim=start=15,asetpts=PTS-STARTPTS[s3];[p1][s1][p2][s2][p3][s3]concat=n=3:v=1:a=1[v][a]" -map "[v]" -map "[a]" -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/in-ramp.mp4"
```

## Frame rate

- `-vf fps=30` drops or repeats frames to reach 30; motion keeps its speed.
  60 to 30 is clean; 24 to 30 repeats some frames and can judder a little.
- Variable to constant (phone footage): `fps=30` before any join, xfade or
  `setpts=N/...` recipe.
- Smooth up-conversion, 30 to 60 (slow): `minterpolate=fps=60:mi_mode=mci`.
- Match the project: clips for a 30 fps edit all become 30 fps first.

## All-intra proxy

Every frame becomes a key frame, so a seek to any moment decodes exactly one
frame: a browser `<video>`, a scrubber or a frame grab lands where asked. Create
makes these itself when a clip comes in with `from`; make one by hand only for
work outside Create.

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -map 0:v:0 -map 0:a:0? -vf fps=30 -c:v libx264 -g 1 -crf 16 -preset veryfast -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/in-proxy.mp4"
```

A transparent clip keeps its alpha as VP9 in WebM (for an alpha WebM source,
add `-c:v libvpx-vp9` before its `-i`):

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "keyed.mov" -map 0:v:0 -map 0:a:0? -vf fps=30 -c:v libvpx-vp9 -g 1 -crf 24 -b:v 0 -row-mt 1 -auto-alt-ref 0 -pix_fmt yuva420p -c:a libopus -b:a 160k "OUT/keyed-proxy.webm"
```

Use the project's frame rate in `fps=`. A proxy is 3 to 10 times larger than its
source: keep it for working, never hand it over as the final file. Check it is
all-intra with the `pict_type` probe in `probe-and-check.md`.
