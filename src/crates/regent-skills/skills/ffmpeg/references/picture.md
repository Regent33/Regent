# The picture

Try `edit_video` first: `crop`, `resize`, `overlay` and `captions` cover the
plain cases, and newer builds add `color` and `chroma_key` (check its
description). These recipes are for the rest. Every command reads local files
only (`-protocol_whitelist file` before each `-i`), refuses to overwrite
(`-n`), and writes a new file in `OUT/`. Only the `-vf` or `-filter_complex`
part changes between recipes; the rest is the web encode:
`-c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart`.

A comma inside an expression (`min(iw,ih)`, `between(t,1,4)`) must sit inside
single quotes, or ffmpeg reads it as the end of a filter.

## Shapes: 16:9, 9:16, 1:1

| Shape | Common size | For |
| --- | --- | --- |
| 16:9 | 1920x1080, 3840x2160 | YouTube, screens, TV |
| 9:16 | 1080x1920 | Shorts, Reels, TikTok, Stories |
| 1:1 | 1080x1080 | feed posts |
| 4:5 | 1080x1350 | tall feed posts |

Sizes must be even. `scale=-2:1080` keeps the shape and rounds the width to an
even number.

**Fit, with bars** (nothing is cut off):

```
-vf "scale=1080:1920:force_original_aspect_ratio=decrease,pad=1080:1920:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1"
```

**Fill, cropping the edges** (no bars, the centre kept):

```
-vf "scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,setsar=1"
```

**Crop where the subject is.** From 1920x1080 to 9:16 the crop is 608 wide
(1080 x 9 / 16, made even). `x` slides it: 0 is the left edge, 1312 the right,
656 the centre. Look at a still first and put the subject in it.

```
-vf "crop=608:1080:900:0,scale=1080:1920,setsar=1"
```

**Square from anything:** `-vf "crop='min(iw,ih)':'min(iw,ih)',scale=1080:1080,setsar=1"`.

**Vertical with a blurred fill:** the clip whole in the middle, over a blurred,
enlarged copy of itself. It looks finished where plain bars look empty.

```
-filter_complex "[0:v]split[bg][fg];[bg]scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,boxblur=24:2[bg];[fg]scale=1080:-2[fg];[bg][fg]overlay=(W-w)/2:(H-h)/2,setsar=1[v]" -map "[v]" -map 0:a?
```

## Stabilising

`deshake` is built in and runs in one pass. The crop and scale afterwards hide
the moving edges:

```
-vf "deshake,crop=trunc(iw*0.94/2)*2:trunc(ih*0.94/2)*2,scale=1920:1080,setsar=1"
```

Steadier results come from vid.stab, if this build has it
(`ffmpeg -hide_banner -filters` lists `vidstabdetect`). Two passes, with the
terminal's `cwd` set to `OUT/` so the motion file lands there:

```
ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "D:/footage/walk.mp4" -vf vidstabdetect=shakiness=6:accuracy=15:result=walk.trf -f null -
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "D:/footage/walk.mp4" -vf "vidstabtransform=input=walk.trf:smoothing=20,unsharp=5:5:0.6" -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "walk-steady.mp4"
```

`smoothing` is how many frames each side are averaged: higher is calmer and
crops more.

## Colour

Small steps look natural. Change one thing, look at a still, then the next.

**eq**, the basic dials:

```
-vf "eq=brightness=0.03:contrast=1.1:saturation=1.15:gamma=1.0"
```

| Dial | No change | Useful range |
| --- | --- | --- |
| `brightness` | 0 | -0.1 to 0.1 |
| `contrast` | 1 | 0.8 to 1.3 |
| `saturation` | 1 (0 is grey) | 0 to 1.5 |
| `gamma` | 1 | 0.8 to 1.3 (above 1 lifts the shadows) |

**curves**, for a shaped response. Presets: `lighter`, `darker`,
`increase_contrast`, `medium_contrast`, `strong_contrast`, `linear_contrast`,
`vintage`, `cross_process`, `negative`, `color_negative`.

```
-vf "curves=preset=medium_contrast"
-vf "curves=all='0/0 0.25/0.2 0.75/0.82 1/1'"
```

The second is a gentle S curve: darker shadows, brighter highlights. Points are
`input/output` from 0 to 1. Per channel: `r=`, `g=`, `b=` in place of `all=`.

**A LUT** (`.cube`, `.3dl`) applies a finished look. With the terminal's `cwd`
set to the LUT's folder:

```
-vf "lut3d=file=teal-orange.cube"
```

A LUT made for log footage expects log footage. If the camera shot log, the
conversion LUT (log to Rec.709) goes first, then the look.

Quick looks: black and white `hue=s=0`; warmer
`colorbalance=rm=0.04:bm=-0.04`; a soft vignette `vignette=PI/5`; light
sharpening `unsharp=5:5:0.5`; light denoise `hqdn3d=2:1:3:3`.

## Text on screen

`drawtext` needs a font file. On Windows every PC has
`C:/Windows/Fonts/segoeui.ttf` (bold: `segoeuib.ttf`). Put the words in a text
file with `write_file` and use `textfile=` with `expansion=none`: no quoting
traps, and no `%{...}` in the text is ever expanded. Run with `cwd` set to the
folder holding `title.txt`.

```
-vf "drawtext=fontfile='C\:/Windows/Fonts/segoeuib.ttf':textfile=title.txt:expansion=none:fontsize=72:fontcolor=white:x=(w-text_w)/2:y=h*0.78:box=1:boxcolor=black@0.45:boxborderw=24:enable='between(t,1,5)'"
```

- Size: about 1/15 of the height for a title (72 on 1080), 1/24 for a caption.
- `enable='between(t,1,5)'` shows it from 1 s to 5 s.
- Fade it in over half a second from 1 s:
  `alpha='if(lt(t,1),0,if(lt(t,1.5),(t-1)/0.5,1))'`.
- Keep text inside the middle 90% of the frame, so no phone or TV cuts it.
- A designed lower third or title card is better made in Create as a
  transparent MOV, then laid on top with `overlay`.

## Burned captions

The `captions` operation of `edit_video` does this. By hand, with `cwd` at the
captions file:

```
-vf "subtitles=captions.srt:force_style='FontName=Segoe UI,FontSize=18,PrimaryColour=&H00FFFFFF,OutlineColour=&H80000000,BorderStyle=1,Outline=2,Shadow=0,MarginV=40'"
```

- `FontSize` is measured on a 288-line canvas whatever the video's height:
  16 is the default, 18 to 22 reads well on a phone.
- Colours are `&HAABBGGRR`: alpha first (00 is solid), then blue, green, red.
- `.srt`, `.vtt` and `.ass` all work; an `.ass` keeps its own styles unless
  `force_style` overrides them.

Captions the viewer can turn on and off, not burned in (MP4):

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "in.mp4" -protocol_whitelist file -i "captions.srt" -map 0:v -map 0:a? -map 1 -c copy -c:s mov_text -metadata:s:s:0 language=eng "OUT/in-cc.mp4"
```

## Overlays and picture-in-picture

A logo, top right, 40 px in, 230 px wide, at 60% opacity. A still image
repeats its one frame for the whole video:

```
-filter_complex "[1:v]scale=230:-1,format=rgba,colorchannelmixer=aa=0.6[logo];[0:v][logo]overlay=W-w-40:40[v]" -map "[v]" -map 0:a?
```

Picture-in-picture: the second clip at 640 px wide, with a 4 px white border,
bottom right, from 3 s, playing from its own start:

```
-filter_complex "[1:v]setpts=PTS-STARTPTS+3/TB,scale=640:-2,pad=iw+8:ih+8:4:4:color=white[pip];[0:v][pip]overlay=W-w-48:H-h-48:eof_action=pass[v]" -map "[v]" -map 0:a?
```

`eof_action=pass` lets the main video carry on after the small one ends.
Side by side: `[0:v][1:v]hstack=inputs=2[v]`; stacked: `vstack`. Both need the
same height (hstack) or width (vstack): scale one first.

## Green screen

Key out the green, clean the green fringe, then lay the subject over a
background:

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "background.mp4" -protocol_whitelist file -i "greenscreen.mp4" -filter_complex "[1:v]chromakey=color=0x00D000:similarity=0.12:blend=0.06,despill=type=green[fg];[0:v][fg]overlay=(W-w)/2:H-h:shortest=1[v]" -map "[v]" -map 1:a? -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart "OUT/composite.mp4"
```

- `color`: the screen's colour. Real screens are a duller green than
  `0x00FF00`; look at a still and guess, then tune.
- `similarity`: raise it until the screen is gone, lower it if the subject's
  edges eat in. 0.08 to 0.2 is typical.
- `blend`: softens the edge. 0.02 to 0.1.
- `despill=type=green` takes the green cast off hair and edges; use
  `type=blue` for a blue screen.
- `colorkey=0x00FF00:0.1:0.05` does the same in RGB, for graphics rendered on
  an exact flat colour.

The subject alone, transparent, for Create or another editor (a `.webm` keeps
its alpha when brought into Create with `from`):

```
ffmpeg -hide_banner -nostdin -n -protocol_whitelist file -i "greenscreen.mp4" -vf "chromakey=color=0x00D000:similarity=0.12:blend=0.06,despill=type=green,format=yuva420p" -c:v libvpx-vp9 -pix_fmt yuva420p -crf 30 -b:v 0 -row-mt 1 -auto-alt-ref 0 -c:a libopus "OUT/subject.webm"
```

For a ProRes 4444 MOV instead, see `export.md`.

A locked-off shot in front of any still background: `backgroundkey` (ffmpeg 7
and later) keys out whatever matches the first frame:
`backgroundkey=threshold=0.08:similarity=0.1:blend=0`. The subject must not be
in the first frame.
