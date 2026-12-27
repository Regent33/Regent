'use client';
// Text with its file paths linked — only the paths the shell confirms exist.
// Ctrl+click (Cmd+click on macOS) or Ctrl+Enter on a focused link opens the
// file and redirects to its folder; Alt+click or Alt+Enter opens a workspace
// file in the panel beside the chat; a plain click still just selects text.
// Holding the modifier over a link shows the affordance (accent underline,
// pointer); otherwise it reads as the text it is.
import { useMemo, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from 'react';
import { t } from '@/shared/i18n/t';
import { type PathHit, usePathHit } from '@/shared/infrastructure/pathStat';
import { findPaths } from '@/shared/kernel/pathDetect';
import { IS_MAC, isBesideGesture, isLinkGesture, relativeInside } from '@/shared/kernel/pathLinks';
import { activatePath, openBeside, useLinkBase, useModifierHeld } from '@/shared/state/pathLinks';

export function PathText({ text, codeSpan = false }: { text: string; codeSpan?: boolean }) {
  const matches = useMemo(() => findPaths(text, { codeSpan }), [text, codeSpan]);
  if (matches.length === 0) return <>{text}</>;
  const parts: ReactNode[] = [];
  let last = 0;
  for (const m of matches) {
    if (m.start > last) parts.push(text.slice(last, m.start));
    parts.push(<PathLink key={m.start} path={m.path} />);
    last = m.end;
  }
  if (last < text.length) parts.push(text.slice(last));
  return <>{parts}</>;
}

function PathLink({ path }: { path: string }) {
  const base = useLinkBase();
  const hit = usePathHit(path, base);
  const held = useModifierHeld();
  const [hover, setHover] = useState(false);
  // Unknown or missing: plain text. Never a guessed link.
  if (hit === undefined || hit === null) return <>{path}</>;
  const rel = hit.dir || base === undefined ? undefined : relativeInside(hit.path, base);
  return (
    <PathLinkView
      path={path}
      hit={hit}
      armed={hover && (held === 'open' || (held === 'beside' && rel !== undefined))}
      onHover={setHover}
      onActivate={() => activatePath(hit)}
      onBeside={rel === undefined ? undefined : () => openBeside(rel)}
    />
  );
}

interface PathLinkViewProps {
  readonly path: string;
  readonly hit: PathHit;
  /** Hovered with the modifier held. */
  readonly armed: boolean;
  readonly onHover: (hover: boolean) => void;
  readonly onActivate: () => void;
  /** Only for a file the side panel can reach: one inside the workspace. */
  readonly onBeside?: () => void;
  readonly mac?: boolean;
}

/** Hook-free so its handlers are tested directly. */
export function PathLinkView({ path, hit, armed, onHover, onActivate, onBeside, mac = IS_MAC }: PathLinkViewProps) {
  const s = t().fileLinks;
  const gesture = (e: MouseEvent | KeyboardEvent) =>
    isLinkGesture(e, mac) ? onActivate : isBesideGesture(e) ? onBeside : undefined;
  const activate = (e: MouseEvent | KeyboardEvent) => {
    const run = gesture(e);
    if (run === undefined) return;
    e.preventDefault();
    e.stopPropagation(); // a link inside a tool row's <summary> must not toggle it
    run();
  };
  const hint = hit.opens ? s.openHint(mac) : s.revealHint(mac);
  return (
    <span
      role="link"
      tabIndex={0}
      title={onBeside === undefined ? hint : `${hint}. ${s.besideHint(mac)}`}
      className={`rounded-sm underline-offset-2 outline-none focus-visible:ring-1 focus-visible:ring-accent ${
        armed ? 'cursor-pointer text-accent-hover underline' : 'hover:underline hover:decoration-dotted'
      }`}
      onMouseEnter={() => onHover(true)}
      onMouseLeave={() => onHover(false)}
      // Keep the gesture from starting a text selection; a plain press selects.
      onMouseDown={(e) => {
        if (gesture(e) !== undefined) e.preventDefault();
      }}
      onClick={activate}
      onKeyDown={(e) => {
        if (e.key === 'Enter') activate(e);
      }}
    >
      {path}
    </span>
  );
}
