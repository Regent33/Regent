# Probe and check

Every command here reads local files only: `-protocol_whitelist file` before
the file, and `--` before its name in ffprobe. Run them with the `terminal`
tool. `OUT/` is the `video` folder of the session's artifacts folder.

## The probe to run first

```
ffprobe -v error -protocol_whitelist file -show_entries format=duration,size,bit_rate:stream=index,codec_type,codec_name,profile,width,height,sample_aspect_ratio,pix_fmt,r_frame_rate,avg_frame_rate,sample_rate,channels,channel_layout:stream_tags=alpha_mode,rotate:stream_side_data=rotation -of json -- "in.mp4"
```

| Field | What it says | What to do with it |
| --- | --- | --- |
| `format.duration` | length in seconds | trim points, fade-out start, xfade offsets |
| `codec_type` | `video`, `audio`, `subtitle`, `data` | no `audio` = nothing to fade or mix from this file |
| `codec_name` | `h264`, `hevc`, `prores`, `vp9`, `aac`, `opus`... | a stream copy only works when it already suits the target |
| `width`, `height` | the stored picture size | crop, pad and overlay maths |
| `sample_aspect_ratio` | `1:1` means square pixels | anything else: add `setsar=1` after scaling |
| `pix_fmt` | `yuv420p`, `yuv420p10le`, `yuv422p10le`, `yuva420p`... | a web MP4 needs `-pix_fmt yuv420p` from anything else |
| `r_frame_rate`, `avg_frame_rate` | equal: a constant rate | different: variable rate; conform with `fps=` |
| `alpha_mode` tag `1` | a WebM with a transparent layer | decode it with `-c:v libvpx-vp9` before its `-i` |
| `rotation` or `rotate` | a phone clip stored sideways | ffmpeg turns it upright while decoding: plan for the turned size |
| `sample_rate`, `channels` | the sound's format | before mixing different rates: `aresample=48000` on each |

Frame rates read as fractions: `30000/1001` is 29.97, `24000/1001` is 23.976,
`30/1` is 30.

A pixel format has alpha when its name starts with `yuva`, `rgba`, `bgra`,
`argb`, `abgr`, `gbrap` or `ya`.

## A short summary for the user

```
ffprobe -v error -protocol_whitelist file -show_entries format=duration:stream=codec_type,codec_name,width,height,r_frame_rate -of default=noprint_wrappers=1 -- "in.mp4"
```

Say it in words: "1920x1080, 29.97 fps, H.264 with AAC stereo, 2 min 14 s".

## The exact frame count

Counting decodes the whole stream, so it is slow on long files. Use it to check
a result, not to plan.

```
ffprobe -v error -protocol_whitelist file -select_streams v:0 -count_frames -show_entries stream=nb_read_frames -of default=nokey=1:noprint_wrappers=1 -- "out.mp4"
```

Expected: length x frame rate. 10 s at 30 fps is 300 frames.

## Where the key frames are

A cut without re-encoding can start only on a key frame. List them:

```
ffprobe -v error -protocol_whitelist file -select_streams v:0 -skip_frame nokey -show_entries frame=pts_time -of csv=p=0 -- "in.mp4"
```

One time per line. Gaps of 1 to 10 s are normal for phone and camera files.
On a long file, look at the first part only with `-read_intervals "%+30"` (the
first 30 s), placed before `-show_entries`.

Is every frame a key frame (an all-intra file)?

```
ffprobe -v error -protocol_whitelist file -read_intervals "%+5" -select_streams v:0 -show_entries frame=pict_type -of csv=p=0 -- "proxy.mp4"
```

Every line should read `I`. A `P` or `B` means it is not all-intra.

## Loudness

```
ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "in.mp4" -map 0:a:0 -af ebur128=peak=true:framelog=quiet -f null -
```

`-f null -` decodes and writes nothing. The summary at the end of the output
gives `I:` (integrated loudness, in LUFS), `LRA:` (loudness range, in LU) and
`Peak:` (true peak, in dBFS).

| Where it goes | Target | True peak |
| --- | --- | --- |
| web, YouTube, Spotify, social | -14 LUFS | -1 dBFS or lower |
| podcasts | -16 LUFS | -1 dBFS |
| broadcast (EBU R128) | -23 LUFS | -1 dBFS |

## Silence and black frames

Silent stretches (to cut later, see `sound.md`):

```
ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "in.mp4" -map 0:a:0 -af silencedetect=noise=-35dB:d=0.6 -f null -
```

Black stretches (a render that starts black, a gap left by a bad join):

```
ffmpeg -hide_banner -nostdin -protocol_whitelist file -i "out.mp4" -map 0:v:0 -vf blackdetect=d=0.2:pix_th=0.1 -f null -
```

Each prints `_start`, `_end` and `_duration` lines. None printed: none found.

## A still to look at

```
ffmpeg -hide_banner -nostdin -n -ss 7.5 -protocol_whitelist file -i "out.mp4" -frames:v 1 "OUT/check-7.5s.png"
```

Take the middle (length / 2) and every moment that matters: a transition, a
caption, the first frame. The last frame: `-sseof -0.2` in place of `-ss`.
Look at it with `vision_analyze`.

A PNG keeps transparency. For a WebM with alpha, put `-c:v libvpx-vp9` before
`-i`, or the still comes out opaque.

## After every raw export

1. Run the first probe on the output.
2. Compare each line with what was asked:

   | Asked | Read back | Good when |
   | --- | --- | --- |
   | codec | `codec_name` | `h264`, `hevc`, `prores`, `vp9` or `gif`, as asked |
   | size | `width` x `height` | exactly the size asked, both even |
   | frame rate | `r_frame_rate` | the rate asked (a GIF rounds to whole hundredths of a second) |
   | length | `format.duration` | within one frame of the plan |
   | pixel format | `pix_fmt` | MP4 `yuv420p`; ProRes 4444 `yuva444p10le` or `yuva444p12le`; WebM `yuva420p`, or `yuv420p` with `alpha_mode` 1 |
   | sound | an `audio` stream | there unless muted: `aac` in MP4, `opus` in WebM, `pcm_s16le` in MOV |
   | loudness | `I:` from `ebur128` | within 1 LU of the target |

3. Look at a still, as above.
4. Tell the user the path and what the file is (size, length, codec), and
   anything you could not do.

A mismatch is a fault in the command, not in the report. Fix the command and
run it again into a new name.
