// React 19 compares `dangerouslySetInnerHTML` by object identity, so a fresh
// `{ __html }` on every render rewrites innerHTML on every render. Butler's
// diagram was rebuilt with each caption update, restarting its drawing until
// the figure never finished (live, 2026-10-19). Same markup, same object.
import { useMemo } from 'react';

export function useInnerHtml(html: string): { __html: string } {
  return useMemo(() => ({ __html: html }), [html]);
}
