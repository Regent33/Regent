// Playback and history glyphs, from Tabler Icons (MIT, (c) Paweł Kuna).
// Re-exported from icons.tsx, so importers keep one import path.
import { base, type IconProps } from '@/shared/ui/iconBase';
import { glyph } from '@/shared/ui/iconsShell';

/** A solid one: a stroked triangle reads as a hollow shape at 16px. */
const solid = (d: string) => (p: IconProps) => (
  <svg {...base(p)} fill="currentColor" stroke="none">
    <path d={d} />
  </svg>
);

export const PlayIcon = solid(
  'M6 4v16a1 1 0 0 0 1.524 .852l13 -8a1 1 0 0 0 0 -1.704l-13 -8a1 1 0 0 0 -1.524 .852z',
);
export const PauseIcon = solid(
  'M9 4h-2a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h2a2 2 0 0 0 2 -2v-12a2 2 0 0 0 -2 -2zM17 4h-2a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h2a2 2 0 0 0 2 -2v-12a2 2 0 0 0 -2 -2z',
);
export const ArrowLeftIcon = glyph(
  'M5 12l14 0',
  'M5 12l6 6',
  'M5 12l6 -6',
);
export const RepeatIcon = glyph(
  'M4 12v-3a3 3 0 0 1 3 -3h13m-3 -3l3 3l-3 3',
  'M20 12v3a3 3 0 0 1 -3 3h-13m3 3l-3 -3l3 -3',
);
export const DownloadIcon = glyph(
  'M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-2',
  'M7 11l5 5l5 -5',
  'M12 4l0 12',
);
export const HistoryIcon = glyph(
  'M12 7v5l3 3',
  'M13 20.94a9 9 0 1 0 -4.087 -.49',
  'M4 21h5v-5',
);
