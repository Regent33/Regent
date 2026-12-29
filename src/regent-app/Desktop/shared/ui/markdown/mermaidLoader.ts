// Lazy singleton mermaid loader — mirrors highlighter.ts's pattern (load once,
// cache the promise) so a chat message with no diagrams never pulls the
// mermaid chunk. `securityLevel: 'strict'` sanitizes label HTML and drops
// click handlers, so the rendered SVG is safe to inject via
// dangerouslySetInnerHTML. Client-only: callers must be inside a 'use client'
// component and only call this after mount, or the dynamic import would
// otherwise be pulled into the server/static-export bundle.

export type MermaidTheme = 'default' | 'dark';

/** Ink, teal and greys, as everything on the paper, each with letters that can
 * be read on it (4.5:1 or more). Mermaid only draws what fromMermaid can't read. */
const COLOURS = [
  { fill: '#00706b', text: '#ffffff' },
  { fill: '#33332f', text: '#ffffff' },
  { fill: '#9ed8d5', text: '#121211' },
  { fill: '#64645f', text: '#ffffff' },
  { fill: '#cfcfca', text: '#121211' },
] as const;
const scale = Object.fromEntries(
  Array.from({ length: 12 }, (_, i) => [
    [`cScale${i}`, COLOURS[i % COLOURS.length].fill],
    [`cScaleLabel${i}`, COLOURS[i % COLOURS.length].text],
    [`cScalePeer${i}`, COLOURS[i % COLOURS.length].fill],
    [`pie${i + 1}`, COLOURS[i % COLOURS.length].fill],
  ]).flat(),
);
let initPromise: Promise<typeof import('mermaid').default> | undefined;
let currentTheme: MermaidTheme = 'default';

function configure(mermaid: typeof import('mermaid').default, theme: MermaidTheme): void {
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: 'strict',
    theme,
    fontFamily: 'inherit',
    // A timeline draws its lines in the ink of the words on its boxes: white on
    // the light paper. And it brightens the lower boxes until white is unreadable.
    themeCSS: '.lineWrapper line { stroke: currentColor; } .eventWrapper { filter: none; }',
    // Dagre lays each edge label out as a dummy node on a rank of its own, so
    // labels on edges spanning the SAME two ranks sit side by side and are
    // separated by nodeSpacing. At the stock 50 a hub node (one nameserver
    // with "ask authoritative NS" / "returns IP A record" / "holds DNS
    // records" all meeting at it) crushed them into one band where they
    // overlapped and read as clipped text — so nodeSpacing is the knob that
    // matters here. rankSpacing rises only modestly: the stage is
    // height-constrained (max-h on the svg), so extra vertical growth is paid
    // for by scaling the whole diagram — and its text — down.
    // wrappingWidth: short phrases ("Claude Code gets a token") stay on one line.
    flowchart: { nodeSpacing: 100, rankSpacing: 62, padding: 16, wrappingWidth: 260 },
    // A point's name stood half under its dot.
    quadrantChart: { pointTextPadding: 11, pointLabelFontSize: 15 },
    // Charts: readable axis words and each bar's value on it; padding keeps
    // the month names inside the frame and the unit off the axis numbers.
    xyChart: {
      showDataLabel: true,
      xAxis: { labelFontSize: 18, labelPadding: 12 },
      yAxis: { labelFontSize: 16, titleFontSize: 18, titlePadding: 14 },
    },
    themeVariables: {
      // Label chips in the paper's own colour (--paper, see tokens.css).
      // Mermaid's dark theme paints them #e8e8e8, which reads as a stack of
      // sticky notes and makes every collision maximally loud.
      edgeLabelBackground: theme === 'dark' ? '#121211' : '#fcfcfb',
      ...scale,
      // A mindmap's centre: neutral, so it reads as the hub, not a branch.
      git0: theme === 'dark' ? '#e9e4dc' : '#1d1a16',
      gitBranchLabel0: theme === 'dark' ? '#1d1a16' : '#ffffff',
      // Solid slices: at Mermaid's 0.7 the white numbers fell below 3:1.
      pieOpacity: '1',
      pieSectionTextColor: '#ffffff',
      pieStrokeColor: theme === 'dark' ? '#1c1b1a' : '#ffffff',
      pieOuterStrokeColor: 'transparent',
    },
  });
  currentTheme = theme;
}

function getMermaid(theme: MermaidTheme): Promise<typeof import('mermaid').default> {
  initPromise ??= import('mermaid').then((mod) => {
    configure(mod.default, theme);
    return mod.default;
  });
  // Re-initialize only when the requested theme differs from the last one —
  // cheap, and it keeps the single cached instance.
  return initPromise.then((mermaid) => {
    if (theme !== currentTheme) configure(mermaid, theme);
    return mermaid;
  });
}

let counter = 0;

/** Resolve the effective app theme when a caller does not provide one. The
 * root attribute wins; its absence means system mode. Kept pure at the seam so
 * artifact preview/lightbox regressions are testable without rendering React. */
export function resolveMermaidTheme(
  explicit?: MermaidTheme,
  rootTheme: string | null = typeof document === 'undefined'
    ? null
    : document.documentElement.getAttribute('data-theme'),
  systemDark = typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches,
): MermaidTheme {
  if (explicit) return explicit;
  if (rootTheme === 'dark') return 'dark';
  if (rootTheme === 'light') return 'default';
  return systemDark ? 'dark' : 'default';
}

/** Render mermaid `code` to an SVG string, or throw mermaid's own parse
 * error — the caller falls back to a raw code block with the error text. */
export async function renderMermaid(code: string, theme?: MermaidTheme): Promise<string> {
  const effectiveTheme = resolveMermaidTheme(theme);
  const mermaid = await getMermaid(effectiveTheme);
  counter += 1;
  const { svg } = await mermaid.render(`mermaid-${Date.now()}-${counter}`, code);
  return svg;
}
