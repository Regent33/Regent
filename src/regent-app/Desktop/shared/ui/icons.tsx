// The icon set: one inline-SVG component per glyph, stroke = currentColor,
// from Tabler Icons (MIT, (c) Paweł Kuna). No icon library: copy the paths of a
// glyph here when a surface first needs it. Only the Butler mark is Regent's own.
import { base, type IconProps } from '@/shared/ui/iconBase';
import { glyph } from '@/shared/ui/iconsShell';

export {
  CameraBlackIcon,
  CameraIcon,
  CameraOffIcon,
  HangUpIcon,
  KeyboardIcon,
  MicIcon,
  MicOffIcon,
  ScreenIcon,
  SendIcon,
  StopIcon,
} from '@/shared/ui/iconsMedia';

export {
  ArrowLeftIcon,
  DownloadIcon,
  HistoryIcon,
  PauseIcon,
  PlayIcon,
  RepeatIcon,
} from '@/shared/ui/iconsPlayback';

export { AddIcon as PlusIcon, BinIcon as TrashIcon, CodeFileIcon as CodeIcon } from '@/shared/ui/iconsPages';
export { WorkspaceIcon as FolderIcon } from '@/shared/ui/iconsSettings';

export const SearchIcon = glyph(
  'M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0',
  'M21 21l-6 -6',
);
export const WrenchIcon = glyph('M7 10h3v-3l-3.5 -3.5a6 6 0 0 1 8 8l6 6a2 2 0 0 1 -3 3l-6 -6a6 6 0 0 1 -8 -8l3.5 3.5');
export const FileIcon = glyph(
  'M14 3v4a1 1 0 0 0 1 1h4',
  'M17 21h-10a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2',
);
export const NewFileIcon = glyph(
  'M14 3v4a1 1 0 0 0 1 1h4',
  'M17 21h-10a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2',
  'M12 11l0 6',
  'M9 14l6 0',
);
export const NewFolderIcon = glyph(
  'M12 19h-7a2 2 0 0 1 -2 -2v-11a2 2 0 0 1 2 -2h4l3 3h7a2 2 0 0 1 2 2v3.5',
  'M16 19h6',
  'M19 16v6',
);
export const PinIcon = glyph(
  'M15 4.5l-4 4l-4 1.5l-1.5 1.5l7 7l1.5 -1.5l1.5 -4l4 -4',
  'M9 15l-4.5 4.5',
  'M14.5 4l5.5 5.5',
);
export const MapPinIcon = glyph(
  'M9 11a3 3 0 1 0 6 0a3 3 0 0 0 -6 0',
  'M17.657 16.657l-4.243 4.243a2 2 0 0 1 -2.827 0l-4.244 -4.243a8 8 0 1 1 11.314 0',
);
export const ChevronDownIcon = glyph('M6 9l6 6l6 -6');
export const MinusIcon = glyph('M5 12l14 0');
export const SquareIcon = glyph('M3 5a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14');
export const CloseIcon = glyph(
  'M18 6l-12 12',
  'M6 6l12 12',
);
/** The bottom panel's toggle. */
export const TerminalIcon = glyph(
  'M8 9l3 3l-3 3',
  'M13 15l3 0',
  'M3 6a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2l0 -12',
);

export const ButlerIcon = (p: IconProps) => (
  // The Butler Mode mark (assets/ButlerModeIcon.svg) — filled, unlike the
  // stroke set, so it overrides the base fill/stroke.
  <svg {...base(p)} viewBox="0 0 1408 1472" fill="currentColor" stroke="none">
    <path d="M704 64q133 0 226.5 93.5T1024 384t-93.5 226.5T704 704t-226.5-93.5T384 384t93.5-226.5T704 64zm272 322q-39 8-111.5-7.5T742 342q-34-15-65-34.5t-71-49t-62-43.5q16 119-112 170q1 113 80.5 192T704 656t191.5-79T976 386zm-142 893H580q-10 0-26-4t-38-20t-29-40q-16-54-27-162t-17-192.5t-13-93.5q-7 3-31.5 16T348 806q-30 11-82 30t-82 30.5t-66.5 27.5t-59 32.5T24 960q-24 64-24 512h1408q0-112-5.5-292T1384 960q-12-17-34.5-33.5t-59-32.5t-66.5-27.5t-82-30.5t-82-30q-26-10-50.5-23T978 767q-7 9-11.5 93.5t-14 192.5t-25.5 162q-7 24-29 40t-38 20t-26 4zM704 800l192-64v192l-192-64l-192 64V736zm0 224q-12 0-22-9.5T672 992t10-22.5t22-9.5t22 9.5t10 22.5t-10 22.5t-22 9.5zm0 128q-12 0-22-9.5t-10-22.5t10-22.5t22-9.5t22 9.5t10 22.5t-10 22.5t-22 9.5z" />
  </svg>
);

export const ErrorIcon = glyph(
  'M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0',
  'M12 8v4',
  'M12 16h.01',
);
export const PaperclipIcon = glyph('M15 7l-6.5 6.5a1.5 1.5 0 0 0 3 3l6.5 -6.5a3 3 0 0 0 -6 -6l-6.5 6.5a4.5 4.5 0 0 0 9 9l6.5 -6.5');
export const CopyIcon = glyph(
  'M7 9.667a2.667 2.667 0 0 1 2.667 -2.667h8.666a2.667 2.667 0 0 1 2.667 2.667v8.666a2.667 2.667 0 0 1 -2.667 2.667h-8.666a2.667 2.667 0 0 1 -2.667 -2.667l0 -8.666',
  'M4.012 16.737a2.005 2.005 0 0 1 -1.012 -1.737v-10c0 -1.1 .9 -2 2 -2h10c.75 0 1.158 .385 1.5 1',
);
export const CheckIcon = glyph('M5 12l5 5l10 -10');
/** The branch a chat works on. */
export const WorktreeIcon = glyph(
  'M5 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0',
  'M5 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0',
  'M15 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0',
  'M7 8l0 8',
  'M9 18h6a2 2 0 0 0 2 -2v-5',
  'M14 14l3 -3l3 3',
);
/** Make this fill the window. */
export const ExpandIcon = glyph(
  'M4 8v-2a2 2 0 0 1 2 -2h2',
  'M4 16v2a2 2 0 0 0 2 2h2',
  'M16 4h2a2 2 0 0 1 2 2v2',
  'M16 20h2a2 2 0 0 0 2 -2v-2',
);
/** Give the space back. */
export const CollapseIcon = glyph(
  'M15 19v-2a2 2 0 0 1 2 -2h2',
  'M15 5v2a2 2 0 0 0 2 2h2',
  'M5 15h2a2 2 0 0 1 2 2v2',
  'M5 9h2a2 2 0 0 0 2 -2v-2',
);
export const RefreshIcon = glyph(
  'M20 11a8.1 8.1 0 0 0 -15.5 -2m-.5 -4v4h4',
  'M4 13a8.1 8.1 0 0 0 15.5 2m.5 4v-4h-4',
);
