'use client';
// Replaces the native WebView2/Chromium right-click menu (Back/Reload/
// Inspect — the single biggest "this is just a browser tab" tell) with a
// small custom one: Cut/Copy/Paste/Select all, only the items that apply to
// whatever was actually clicked. Mounted once at the shell root.
import { useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { menuForTarget, type MenuItemId } from '@/shared/ui/contextMenu/menuForTarget';
import { canPasteHere, runMenuAction } from '@/shared/ui/contextMenu/actions';
import { usePresence } from '@/shared/ui/usePresence';
import { MenuGlide } from '@/shared/ui/MenuGlide';
import { menuStep } from '@/shared/ui/menuStep';

interface OpenMenu {
  readonly x: number;
  readonly y: number;
  readonly items: readonly { readonly id: MenuItemId; readonly enabled: boolean }[];
  /** Selection text captured while it was still live (see actions.ts). */
  readonly selected: string;
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable;
}

// Clamp so the menu never renders partly off-screen near an edge/corner.
function clamp(x: number, y: number, width: number, height: number): { x: number; y: number } {
  return {
    x: Math.min(x, window.innerWidth - width - 4),
    y: Math.min(y, window.innerHeight - height - 4),
  };
}

const MENU_WIDTH = 160;
const ITEM_HEIGHT = 34;

export function ContextMenuHost() {
  const s = t().contextMenu;
  const [menu, setMenu] = useState<OpenMenu>();
  const box = useRef<HTMLDivElement>(null);
  // What had the keyboard when the menu came up. It keeps it until an arrow key
  // goes into the menu (sooner would blur, and so save, a name being typed), and
  // gets it back when the menu closes or before an item acts on it.
  const before = useRef<Element | null>(null);
  const giveBack = () => {
    const at = document.activeElement;
    if (!(at instanceof HTMLElement) || !box.current?.contains(at)) return;
    at.blur();
    if (before.current instanceof HTMLElement) before.current.focus({ preventScroll: true });
  };

  useEffect(() => {
    const onContextMenu = (e: MouseEvent) => {
      e.preventDefault();
      // Read the selection HERE, while it is still live. By the time a menu
      // item is clicked, focus has moved and the selection may be gone — which
      // is exactly why the old execCommand-based Copy produced an empty
      // clipboard. Inputs/textareas keep their selection separately from the
      // document one, so check both.
      const target = e.target;
      const editable = isEditableTarget(target);
      let selected = window.getSelection()?.toString() ?? '';
      if (
        selected === '' &&
        (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)
      ) {
        selected = target.value.slice(target.selectionStart ?? 0, target.selectionEnd ?? 0);
      }
      const items = menuForTarget({
        editable,
        hasSelection: selected !== '',
        canPaste: canPasteHere(),
      });
      const { x, y } = clamp(e.clientX, e.clientY, MENU_WIDTH, items.length * ITEM_HEIGHT);
      setMenu({ x, y, items, selected });
    };
    const onDismiss = () => setMenu(undefined);
    window.addEventListener('contextmenu', onContextMenu);
    window.addEventListener('mousedown', onDismiss);
    window.addEventListener('scroll', onDismiss, true);
    window.addEventListener('blur', onDismiss);
    return () => {
      window.removeEventListener('contextmenu', onContextMenu);
      window.removeEventListener('mousedown', onDismiss);
      window.removeEventListener('scroll', onDismiss, true);
      window.removeEventListener('blur', onDismiss);
    };
  }, []);

  useEffect(() => {
    if (menu === undefined) return undefined;
    before.current = document.activeElement;
    const onKey = (e: KeyboardEvent) => {
      const items = [...(box.current?.querySelectorAll<HTMLElement>('button:enabled') ?? [])];
      const at = items.indexOf(document.activeElement as HTMLElement);
      const next = menuStep(e.key, at, items.length);
      if (next !== undefined) items[next]?.focus({ preventScroll: true });
      else if (e.key === 'Escape' || e.key === 'Tab') setMenu(undefined);
      // Enter on an item presses it. With none picked it must not reach the chat box.
      else if (e.key !== 'Enter' || at >= 0) return;
      e.preventDefault();
      e.stopPropagation();
    };
    document.addEventListener('keydown', onKey, true);
    return () => {
      document.removeEventListener('keydown', onKey, true);
      giveBack();
    };
  }, [menu]);

  // Stays up while its exit plays (app/popups.css).
  const { shown, closing } = usePresence(menu);
  if (shown === undefined) return null;

  return (
    <div
      ref={box}
      role="menu"
      data-closing={closing || undefined}
      className="pop-menu fixed z-[100] w-40 origin-top-left pop-sheet rounded-2xl p-1.5"
      style={{ left: shown.x, top: shown.y }}
      // The host's own window-level `mousedown` dismiss listener fires BEFORE
      // a button's `click` — without stopping it here, clicking an item would
      // unmount the menu (via the outside-click handler) before its own
      // onClick ever ran.
      onMouseDown={(e) => e.stopPropagation()}
    >
      <MenuGlide />
      {shown.items.map((item) => (
        <button
          key={item.id}
          type="button"
          role="menuitem"
          disabled={!item.enabled}
          className="relative block w-full cursor-pointer rounded-md px-2.5 py-1.5 text-left text-[13px] font-medium text-text-secondary hover:text-text-primary focus-visible:bg-hover focus-visible:text-text-primary disabled:pointer-events-none disabled:opacity-40"
          // Keep focus (and therefore the caret/selection) on whatever was
          // right-clicked: without this the button takes focus on press, and
          // Cut/Paste lose the input they were meant to act on.
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => {
            giveBack();
            setMenu(undefined);
            void runMenuAction(item.id, shown.selected);
          }}
        >
          {s[item.id]}
        </button>
      ))}
    </div>
  );
}
