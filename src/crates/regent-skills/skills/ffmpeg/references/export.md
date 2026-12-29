# Export

`edit_video`'s `transcode` and `render_video` already make H.264 or H.265 MP4,
ProRes 4444 MOV, VP9 WebM with alpha and GIF, and check the result. Use these
recipes when you need what they do not offer: another quality or a bitrate cap,
a hardware encoder, ProRes 422, a still or a contact sheet. Every command reads
local files only (`-protocol_whitelist file` before each `-i`), refuses to
overwrite (`-n`), and writes a new file in `OUT/`.

## Which one

| For | File | Video | Sound |
| --- | --- | --- | --- |
| the web, phones, chat apps, anyone | `.mp4` | H.264, `yuv420p` | AAC |
| Apple devices, smaller files, archive | `.mp4` | HEVC (H.265), `hvc1` tag | AAC |
| editors, with transparency | `.mov` | ProRes 4444, `yuva444p10le` | PCM |
| the web, with transparency | `.webm` | VP9, `yuva420p` | Opus |
| a short silent loop in a chat or a doc | `.gif` | 256 colours from a palette | none |

## The web: H.264 MP4

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mov" -c:v libx264 -preset medium -crf 20 -profile:v high -pix_fmt yuv420p -movflags +faststart -c:a aac -b:a 192k "OUT/in-web.mp4"
```

- `-crf` sets the quality: 18 looks like the source, 20 to 23 suits the web,
  28 is small and soft. Lower is bigger.
- `-preset`: `slow` makes a smaller file at the same quality and takes longer;
  `veryfast` the opposite.
- `-pix_fmt yuv420p`: every browser and phone plays it. 10-bit or 4:4:4 H.264
  fails on many.
- `-movflags +faststart` puts the index at the front, so playback starts before
  the download ends.
- Width and height must be even.
- Above 1920x1080 at more than 30 fps, add `-level:v 5.2`.
- A ceiling for upload limits: `-maxrate 8M -bufsize 16M`.

## HEVC (H.265) MP4

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mov" -c:v libx265 -preset medium -crf 22 -tag:v hvc1 -pix_fmt yuv420p -movflags +faststart -c:a aac -b:a 192k "OUT/in-hevc.mp4"
```

About half the size of H.264 for the same look. `-tag:v hvc1` lets Apple's
players open it. Some browsers still cannot play HEVC, so for the web keep
H.264.

## ProRes 4444 with alpha (MOV)

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "keyed.webm" -c:v prores_ks -profile:v 4444 -pix_fmt yuva444p10le -vendor apl0 -c:a pcm_s16le "OUT/keyed.mov"
```

- The alpha is only real if the source has it (a keyed clip, a transparent
  render). From an alpha WebM, put `-c:v libvpx-vp9` before its `-i`, or the
  alpha is lost on the way in.
- Big: roughly 30 MB a second at 4K. Fine for handing to an editor, not for
  sending in a chat.
- It reads back as `yuva444p10le` or `yuva444p12le`; both are right.
- ProRes without alpha for an editor: `-profile:v hq -pix_fmt yuv422p10le`.

## VP9 with alpha (WebM)

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "keyed.mov" -c:v libvpx-vp9 -pix_fmt yuva420p -crf 30 -b:v 0 -row-mt 1 -auto-alt-ref 0 -c:a libopus -b:a 128k "OUT/keyed.webm"
```

- `-crf 30 -b:v 0` is constant quality; lower `-crf` for better.
- `-auto-alt-ref 0`: older libvpx builds refuse to encode alpha without it.
- ffprobe reports the stream as `yuv420p` plus a tag `alpha_mode` = `1`; that is
  a WebM with alpha.
- Reading it back, ffmpeg's built-in decoder drops the alpha: put
  `-c:v libvpx-vp9` before its `-i` whenever the transparency matters.

## Hardware encoders, with a fallback

A graphics chip encodes far faster than `libx264`, at a somewhat larger file for
the same look.

| Maker | H.264 | HEVC |
| --- | --- | --- |
| NVIDIA | `h264_nvenc` | `hevc_nvenc` |
| Intel | `h264_qsv` | `hevc_qsv` |
| AMD | `h264_amf` | `hevc_amf` |
| Apple | `h264_videotoolbox` | `hevc_videotoolbox` |

1. See what this ffmpeg has: `ffmpeg -hide_banner -encoders` and look for the
   names above.
2. Listed is not the same as working: there may be no such chip or an old
   driver. Test one second, writing nothing:

   ```
   ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "in.mp4" -t 1 -c:v h264_nvenc -pix_fmt yuv420p -f null -
   ```

   Exit code 0: use it. Otherwise try the next maker's, and in the end
   `libx264`.
3. Encode with a bitrate, which every hardware encoder understands the same
   way. A good rule: width x height x fps x 0.09 bits a second. 1920x1080 at
   30 fps is about 5.6 Mb/s (`-b:v 5600k`); 3840x2160 at 60 is about 45 Mb/s.

   ```
   ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mov" -c:v h264_nvenc -b:v 5600k -maxrate 8400k -bufsize 11200k -pix_fmt yuv420p -movflags +faststart -c:a aac -b:a 192k "OUT/in-nvenc.mp4"
   ```

   For HEVC, use the `hevc_` name and add `-tag:v hvc1`.
4. Always set `-pix_fmt yuv420p`: left alone, a hardware encoder can pick a
   format some players refuse. Then probe the result.

Do the one-second test first rather than chaining a fallback with `||`: a
failed run can leave a partial file, and with `-n` the second command then
refuses that name. Delete a partial file you made before trying again.

## GIF with a palette

A GIF holds 256 colours. Building them from the clip itself, then mapping the
clip onto them, looks far better than ffmpeg's default palette.

One command:

```
ffmpeg -hide_banner -nostdin -n -ss 3 -t 4 -protocol_whitelist file -i "in.mp4" -vf "fps=15,scale=640:-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" -loop 0 "OUT/in.gif"
```

Two steps, when you want to reuse or check the palette:

```
ffmpeg -hide_banner -nostdin -n -ss 3 -t 4 -protocol_whitelist file -i "in.mp4" -vf "fps=15,scale=640:-1:flags=lanczos,palettegen=stats_mode=diff" "OUT/in-palette.png"
ffmpeg -hide_banner -nostdin -n -ss 3 -t 4 -protocol_whitelist file -i "in.mp4" -protocol_whitelist file -i "OUT/in-palette.png" -lavfi "fps=15,scale=640:-1:flags=lanczos[x];[x][1:v]paletteuse=dither=bayer:bayer_scale=4" -loop 0 "OUT/in.gif"
```

- Keep it small: 480 to 720 wide, 10 to 15 fps, a few seconds. Size grows with
  all three.
- `dither`: `bayer` is smaller with a fine pattern; `sierra2_4a` is smoother;
  `none` suits flat graphics.
- `-loop 0` loops for ever. A GIF has no sound, and no more than 50 fps.
- Transparent, from a source with alpha: `palettegen=reserve_transparent=1`
  and `paletteuse=alpha_threshold=128`.

## Thumbnails

One frame at 5 s, as a good JPEG (`-q:v` 2 is high quality; use `.png` for
lossless):

```
ffmpeg -hide_banner -nostdin -n -ss 5 -protocol_whitelist file -i "in.mp4" -frames:v 1 -q:v 2 "OUT/in-thumb.jpg"
```

Let ffmpeg pick a typical frame from the 90 after a starting point (it skips
fades and blinks):

```
ffmpeg -hide_banner -nostdin -n -ss 20 -protocol_whitelist file -i "in.mp4" -vf "thumbnail=n=90,scale=1280:-2" -frames:v 1 "OUT/in-best.jpg"
```

A still at every scene change, into a new, empty folder you made first (`-n`
guards only the pattern's name, not each numbered file):

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -vf "select='gt(scene,0.35)',scale=640:-2" -fps_mode vfr "OUT/in-scenes/scene_%03d.jpg"
```

`0.35` is how different a frame must be to count as a new scene: lower finds
more.

## Contact sheet

Sixteen frames spread across the video, in a 4 x 4 grid:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -vf "fps=1/15,scale=480:-2,tile=4x4:padding=8:margin=8" -frames:v 1 "OUT/in-sheet.png"
```

`fps=1/15` takes one frame every 15 s. Pick it from the length: length / 16,
rounded down (a 4-minute video: 15). Another grid: `tile=3x3` with length / 9.

The time on each frame, Windows font shown, placed before `tile`:

```
drawtext=fontfile='C\:/Windows/Fonts/segoeui.ttf':text='%{pts\:hms}':x=8:y=8:fontsize=24:fontcolor=white:box=1:boxcolor=black@0.5
```

Look at the sheet with `vision_analyze` to find the moments worth cutting to.
