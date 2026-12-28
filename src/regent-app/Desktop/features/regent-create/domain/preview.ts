import type { Kind } from './project';

// How the Create page shows a project: a sandboxed iframe on the read-only
// `regent-create` scheme (src-tauri/src/create_scheme.rs). The page may run
// scripts and nothing more: no same-origin (so no Tauri IPC and no reach into
// the app), no top navigation, no popups. A prototype may also use its forms:
// without that its "submit" never happens. Where a form would send to is
// refused by the page's policy (form-action), so nothing leaves.
export const previewSandbox = (kind: Kind): string =>
  kind === 'prototype' ? 'allow-scripts allow-forms' : 'allow-scripts';

const SLUG = /^[a-z0-9-]{1,48}$/;

/** What the frame loads: a project's own address, or (the dev fixtures only)
 * an inline page. Spread onto the iframe as it is. */
export type FrameSource = { readonly src: string } | { readonly srcDoc: string };

/** WebView2 on Windows serves a custom scheme as `http://<scheme>.localhost`;
 * the other platforms use the scheme itself. Where the platform is read is not
 * this file's business: `windows` comes in from the wiring (di). */
function origin(slug: string, windows: boolean): string {
  if (!SLUG.test(slug)) throw new Error(`not a project name: ${slug}`);
  return `${windows ? 'http://regent-create.localhost' : 'regent-create://localhost'}/${slug}`;
}

/** The address of a project's page with the virtual clock added. */
export const previewUrl = (slug: string, windows: boolean): string => `${origin(slug, windows)}/index.html?clock=1`;

/** The project's poster picture. The version in the query is what makes an
 * edit show: the scheme answers with no-store, but the page keeps its image. */
export const posterUrl = (slug: string, version: number, windows: boolean): string =>
  `${origin(slug, windows)}/poster.png?v=${version}`;

/** How much to shrink a `width` x `height` page to fit a box: the smaller of
 * the two ratios, and never above 1 (a small page is not blown up). */
export function fitScale(boxWidth: number, boxHeight: number, width: number, height: number): number {
  const ok = [boxWidth, boxHeight, width, height].every((n) => Number.isFinite(n) && n > 0);
  return ok ? Math.min(1, boxWidth / width, boxHeight / height) : 1;
}

/** The scale as the chip says it: a whole percent, never 0. */
export const fitPercent = (scale: number): number => Math.max(1, Math.round(scale * 100));
