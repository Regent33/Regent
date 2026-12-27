// Pasted-image preview check on the RUNNING Desktop app (run by hand).
//
// 1. Generates fixtures with ffmpeg (on PATH): PNG, JPEG, animated GIF, WebP,
//    BMP, AVIF and TIFF at 1:1, 16:9, 9:16, 21:9 and 1:4, plus a ~1 KB PNG and
//    three ~18 MB ones (noise, so they don't compress) — all under the 20 MB cap.
// 2. Over CDP, pastes each into the composer as a synthetic ClipboardEvent
//    carrying a DataTransfer, waits for the thumbnail, and records its paint
//    time and box ratio. Screenshots light and dark, then removes the chip.
// 3. With --send it also submits each one and measures the message picture:
//    the box it reserved BEFORE decode vs the image's ratio, and how many
//    `image.get` calls it took (should be 0; 1 for a TIFF, which the webview
//    cannot show), and the loading placeholder's shape. Each send is a real
//    model turn on the owner's key, so it needs --send AND --yes.
//
//   bun scripts/dev/paste_fixtures.ts --fixtures-only [--out DIR]
//   APP_CDP=9222 bun scripts/dev/paste_fixtures.ts [--out DIR] [--only png,avif] [--target URL-PART] [--send --yes]
//
// APP_CDP is the WebView2 remote-debugging port the app was started with
// (WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>).
import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { composerOk, messageOk } from './paste_checks';
import {
  connect,
  installCounter,
  type Pasted,
  paste,
  removeChip,
  removeCounter,
  type Sent,
  sendAndMeasure,
  setTheme,
} from './paste_probe';

const args = process.argv.slice(2);
const flag = (name: string) => args.includes(`--${name}`);
const option = (name: string) => {
  const at = args.indexOf(`--${name}`);
  return at === -1 ? undefined : args[at + 1];
};
const OUT = option('out') ?? join(tmpdir(), 'regent-paste-fixtures');
const ONLY = option('only')?.split(',');
const TIMEOUT_MS = 8000;

interface Fixture {
  readonly name: string;
  readonly mime: string;
  readonly width: number;
  readonly height: number;
  readonly path: string;
  readonly bytes: number;
}

const RATIOS: Record<string, readonly [number, number]> = {
  '1x1': [1600, 1600],
  '16x9': [1920, 1080],
  '9x16': [1080, 1920],
  '21x9': [2520, 1080],
  '1x4': [480, 1920],
};
const FORMATS: Record<string, { ext: string; mime: string; args: string[]; animated?: true }> = {
  png: { ext: 'png', mime: 'image/png', args: ['-pix_fmt', 'rgb24'] },
  jpeg: { ext: 'jpg', mime: 'image/jpeg', args: ['-q:v', '3', '-pix_fmt', 'yuvj420p'] },
  gif: { ext: 'gif', mime: 'image/gif', args: ['-loop', '0'], animated: true },
  webp: { ext: 'webp', mime: 'image/webp', args: ['-c:v', 'libwebp', '-quality', '80'] },
  bmp: { ext: 'bmp', mime: 'image/bmp', args: ['-pix_fmt', 'bgr24'] },
  avif: {
    ext: 'avif',
    mime: 'image/avif',
    args: ['-c:v', 'libaom-av1', '-still-picture', '1', '-crf', '32', '-cpu-used', '8', '-pix_fmt', 'yuv420p'],
  },
  tiff: { ext: 'tiff', mime: 'image/tiff', args: ['-pix_fmt', 'rgb24'] },
};
const NOISE = (w: number, h: number) =>
  `nullsrc=s=${w}x${h},geq=r='random(1)*255':g='random(2)*255':b='random(3)*255',format=rgb24`;

function ffmpeg(source: string, extra: string[], path: string, animated = false): void {
  const frames = animated ? [] : ['-frames:v', '1', '-update', '1'];
  const run = spawnSync('ffmpeg', ['-y', '-v', 'error', '-f', 'lavfi', '-i', source, ...frames, ...extra, path]);
  if (run.status !== 0) throw new Error(`ffmpeg failed for ${path}: ${run.stderr}`);
}

/** Width × height as ffprobe reads the written file — the ratio we check against. */
function probe(path: string): [number, number] {
  const run = spawnSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=width,height', '-of', 'csv=p=0', path]);
  const [w, h] = String(run.stdout).trim().split(',').map(Number);
  if (!w || !h) throw new Error(`ffprobe could not size ${path}`);
  return [w, h];
}

function generate(): Fixture[] {
  mkdirSync(OUT, { recursive: true });
  const jobs: { name: string; fmt: string; source: string; extra?: string[] }[] = [];
  for (const [fmt, spec] of Object.entries(FORMATS)) {
    for (const [ratio, [w, h]] of Object.entries(RATIOS)) {
      const source = spec.animated ? `testsrc2=s=${w}x${h}:r=5:d=2` : `testsrc2=s=${w}x${h}`;
      jobs.push({ name: `${fmt}-${ratio}.${spec.ext}`, fmt, source });
    }
  }
  jobs.push({ name: 'tiny-1x1.png', fmt: 'png', source: 'testsrc2=s=56x56' });
  jobs.push({ name: 'huge-16x9.png', fmt: 'png', source: NOISE(3616, 2034) });
  jobs.push({ name: 'huge-1x4.bmp', fmt: 'bmp', source: NOISE(1224, 4896) });
  jobs.push({ name: 'huge-21x9.tiff', fmt: 'tiff', source: NOISE(3738, 1602), extra: ['-compression_algo', 'raw'] });
  return jobs
    .filter((job) => ONLY === undefined || ONLY.includes(job.fmt))
    .map((job) => {
      const spec = FORMATS[job.fmt] as (typeof FORMATS)[string];
      const path = join(OUT, job.name);
      ffmpeg(job.source, [...spec.args, ...(job.extra ?? [])], path, spec.animated);
      const [width, height] = probe(path);
      return { name: job.name, mime: spec.mime, width, height, path, bytes: statSync(path).size };
    });
}

// ---- Run ------------------------------------------------------------------

async function main(): Promise<void> {
  const fixtures = generate();
  for (const f of fixtures) {
    console.log(`${f.name.padEnd(16)} ${`${f.width}x${f.height}`.padEnd(10)} ${(f.bytes / 1024).toFixed(1).padStart(9)} KB`);
  }
  if (flag('fixtures-only')) return;
  const port = process.env.APP_CDP;
  if (!port) throw new Error('set APP_CDP to the app\'s CDP port (or pass --fixtures-only)');
  if (flag('send') && !flag('yes')) {
    throw new Error(
      `--send makes ${fixtures.length} real model turns on the owner's key, on whatever model the app is set to; add --yes to go ahead`,
    );
  }
  const cdp = await connect(port, option('target'));
  await cdp.call(installCounter);
  try {
    await run(cdp, fixtures);
  } finally {
    await cdp.call(removeCounter); // the app's invoke is its own again
    cdp.close();
  }
}

async function run(cdp: Awaited<ReturnType<typeof connect>>, fixtures: Fixture[]): Promise<void> {
  const results = [];
  for (const f of fixtures) {
    const b64 = readFileSync(f.path).toString('base64');
    await cdp.call(() => {
      (window as unknown as { __pasteChunks: string[] }).__pasteChunks = [];
    });
    for (let at = 0; at < b64.length; at += 4_000_000) {
      await cdp.call((chunk: string) => {
        (window as unknown as { __pasteChunks: string[] }).__pasteChunks.push(chunk);
      }, b64.slice(at, at + 4_000_000));
    }
    const ratio = f.width / f.height;
    const pasted = await cdp.call<Pasted>(paste, f.name, f.mime, TIMEOUT_MS);
    // The composer crops past 3:4 and 4:1 on purpose (min-w-6 / max-w-32 at h-8).
    const thumbOk = composerOk(f, ratio, pasted);
    const sent =
      flag('send') && pasted.title ? await cdp.call<Sent>(sendAndMeasure, pasted.title, TIMEOUT_MS) : undefined;
    const shots: string[] = [];
    for (const theme of ['light', 'dark']) {
      const was = await cdp.call<string | null>(setTheme, theme);
      const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
      const file = join(OUT, `${f.name}.${theme}.png`);
      writeFileSync(file, Buffer.from(shot.data, 'base64'));
      shots.push(file);
      await cdp.call(setTheme, was);
    }
    if (!flag('send') && pasted.title) await cdp.call(removeChip, pasted.title);
    // A format the webview cannot decode (TIFF) has no local preview, so it
    // goes through image.get exactly once, after staging (see messageOk).
    const sentOk = messageOk(f, ratio, sent);
    const firstPaintOk = pasted.kind !== 'thumb' || (pasted.paintMs ?? Infinity) < 100;
    results.push({ ...f, ratio, pasted, sent, thumbOk, firstPaintOk, sentOk, shots });
    console.log(
      `${thumbOk && firstPaintOk && sentOk ? 'PASS' : 'FAIL'} ${f.name.padEnd(16)} ${pasted.kind ?? pasted.error}` +
        ` paint=${pasted.paintMs?.toFixed(0) ?? '-'}ms thumb=${pasted.ratio?.toFixed(3) ?? '-'}` +
        (sent ? ` msg=${sent.kind} reserved=${sent.reserved?.toFixed(3) ?? '-'} want=${ratio.toFixed(3)} image.get=${sent.imageGets}` : ''),
    );
  }
  writeFileSync(join(OUT, 'paste-report.json'), JSON.stringify(results, null, 2));
  console.log(`report: ${join(OUT, 'paste-report.json')}`);
}

await main();
