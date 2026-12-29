// Made-up data for the dev-only `/dev/create` route (app/main.tsx loads it
// only when import.meta.env.DEV). The posters and frame pages stand in for a
// person's own work, so the colours inside them are content, not app chrome.
import type { ExportJob } from '@/features/regent-create/domain/exports';
import type { ProjectDetail, ProjectSummary } from '@/features/regent-create/domain/project';
import type { TranscriptItem } from '@/shared/kernel/transcript';

export const NOW = Date.now();
const H = 3_600_000;

const poster = (bg: string, fg: string, word: string, clear = false) =>
  `data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1000">${
      clear ? '' : `<rect width="1600" height="1000" fill="${bg}"/>`
    }<rect x="420" y="380" width="760" height="240" rx="40" fill="${fg}"/><text x="800" y="530" font-family="Arial" font-weight="700" font-size="96" text-anchor="middle" fill="${bg === 'none' ? '#fff' : bg}">${word}</text></svg>`,
  )}`;

export const RECENT: readonly ProjectSummary[] = [
  { slug: 'launch-sting', title: 'Launch sting', kind: 'motion', width: 1920, height: 1080, version: 4, fps: 30, durationS: 8, updatedMs: NOW - 2 * H },
  { slug: 'pricing-page', title: 'Pricing page, three plans', kind: 'mockup', width: 1440, height: 900, version: 2, updatedMs: NOW - 5 * H },
  { slug: 'onboarding-flow', title: 'Onboarding flow for the mobile app', kind: 'prototype', width: 1080, height: 1920, version: 3, updatedMs: NOW - 26 * H },
  { slug: 'lower-third', title: 'Lower third', kind: 'motion', width: 1920, height: 1080, version: 1, fps: 60, durationS: 4, updatedMs: NOW - 3 * 24 * H },
  { slug: 'event-poster', title: 'Event poster', kind: 'mockup', width: 1080, height: 1350, version: 1, updatedMs: NOW - 6 * 24 * H },
];

const POSTERS: Record<string, string | undefined> = {
  'launch-sting': poster('none', '#00A19B', 'Regent', true),
  'pricing-page': poster('#F4F1EC', '#1F2A37', 'Pricing'),
  'onboarding-flow': poster('#0F172A', '#38BDF8', 'Welcome'),
  'lower-third': poster('none', '#E8590C', 'Live', true),
  // No poster yet: the card shows its placeholder.
  'event-poster': undefined,
};
export const posterOf = (p: ProjectSummary) => POSTERS[p.slug];

export const MOTION: ProjectDetail = {
  ...(RECENT[0] as ProjectSummary),
  versions: [1, 2, 3],
  exports: [
    { name: 'launch-sting-20261120-101500.mp4', bytes: 4_812_000, modifiedMs: NOW - H },
    { name: 'launch-sting-20261119-180210.gif', bytes: 1_204_000, modifiedMs: NOW - 20 * H },
  ],
};

export const MOCKUP: ProjectDetail = { ...(RECENT[1] as ProjectSummary), versions: [1], exports: [] };

export const JOBS: readonly ExportJob[] = [
  { job: 'j2', slug: 'launch-sting', format: 'webm', state: 'working', fraction: 0.42, paths: [] },
  { job: 'j1', slug: 'launch-sting', format: 'pdf', state: 'done', fraction: 1, paths: ['C:\\exports\\launch-sting.pdf'] },
];

export const MOTION_CHAT: readonly TranscriptItem[] = [
  { kind: 'user', text: 'An 8 second launch sting: the Regent wordmark rises in, teal on a see-through background.' },
  { kind: 'tool', name: 'create_project', done: true },
  { kind: 'assistant', streaming: false, text: 'Made **launch-sting**, a 1920×1080 motion at 30 fps. The wordmark rises in over the first two seconds and holds.' },
  { kind: 'user', text: 'Slow the rise down a little and add a soft glow.' },
  { kind: 'tool', name: 'create_project', done: true },
  { kind: 'assistant', streaming: false, text: 'Done in version 4: the rise now takes three seconds, with a soft glow behind the letters.' },
];

export const MOCKUP_CHAT: readonly TranscriptItem[] = [
  { kind: 'user', text: 'A pricing page with three plans and a monthly or yearly switch.' },
  { kind: 'tool', name: 'create_project', done: true },
  { kind: 'assistant', streaming: false, text: 'Made **pricing-page**, a 1440×900 mockup with three screens: Pricing, Checkout and Done.' },
];

const MOTION_PAGE = `<!doctype html><html><body style="margin:0;width:1920px;height:1080px;display:grid;place-items:center;background:transparent;font-family:Arial,sans-serif">
<div style="padding:72px 140px;border-radius:48px;background:#00A19B;color:#fff;font-size:180px;font-weight:700;letter-spacing:-4px;box-shadow:0 0 120px rgba(0,161,155,.45)">Regent</div>
</body></html>`;

const SCREEN = (name: string, body: string) =>
  `<section data-screen="${name}" style="display:none;height:900px;box-sizing:border-box;padding:64px 96px">${body}</section>`;
const plan = (name: string, price: string, strong = false) =>
  `<div style="flex:1;padding:40px;border-radius:24px;background:${strong ? '#1F2A37' : '#fff'};color:${strong ? '#fff' : '#1F2A37'};box-shadow:0 8px 24px rgba(0,0,0,.08)"><div style="font-size:24px">${name}</div><div style="font-size:64px;font-weight:700;margin:16px 0">${price}</div><div style="opacity:.7;font-size:20px">per month</div></div>`;

const MOCKUP_PAGE = `<!doctype html><html><body style="margin:0;background:#F4F1EC;font-family:Arial,sans-serif;color:#1F2A37">
${SCREEN('Pricing', `<h1 style="font-size:64px;margin:24px 0 12px">Plans for every team</h1><p style="font-size:24px;opacity:.7;margin:0 0 48px">Start free, upgrade when you grow.</p><div style="display:flex;gap:32px">${plan('Starter', '$0')}${plan('Team', '$24', true)}${plan('Business', '$64')}</div>`)}
${SCREEN('Checkout', '<h1 style="font-size:56px">Checkout</h1>')}
${SCREEN('Done', '<h1 style="font-size:56px">You are all set</h1>')}
<script>
const show = (n) => document.querySelectorAll('[data-screen]').forEach((s) => (s.style.display = s.dataset.screen === n ? 'block' : 'none'));
show('Pricing');
addEventListener('message', (e) => e.data && e.data.regent === 'screen' && show(e.data.name));
parent.postMessage({ regent: 'ready', screens: ['Pricing', 'Checkout', 'Done'] }, '*');
</script></body></html>`;

export const FRAMES = { motion: MOTION_PAGE, mockup: MOCKUP_PAGE };
