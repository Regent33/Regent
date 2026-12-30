// Executes one menu item. Copy/Cut act on text CAPTURED when the menu opened,
// not on the live selection: clicking a menu button moves focus, and
// `execCommand('copy')` then operates on the button (which has no selection)
// and silently copies nothing. That was the "copy gives an empty clipboard"
// bug — so the text is read once, while the selection is still live, and
// written through the same `copyText` helper the rest of the app uses (it
// handles Windows/Tauri, where the app origin isn't a secure context and
// `navigator.clipboard` can be undefined).
import { copyText, readClipboard } from '@/shared/infrastructure/clipboard';
import type { MenuItemId } from '@/shared/ui/contextMenu/menuForTarget';

export function canPasteHere(): boolean {
  return (
    typeof navigator.clipboard?.readText === 'function' ||
    document.queryCommandSupported?.('paste') === true
  );
}

/** Replace the selection inside an input/textarea/contentEditable. Used
 * by Cut (with '') and Paste (with clipboard text). */
function replaceSelection(el: Element | null, text: string): void {
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    const start = el.selectionStart ?? el.value.length;
    const end = el.selectionEnd ?? el.value.length;
    // React tracks the value on the DOM node, so a plain `el.value = …` is
    // reverted on the next render — go through the native setter and fire the
    // event React actually listens for.
    const setter = Object.getOwnPropertyDescriptor(
      el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype,
      'value',
    )?.set;
    setter?.call(el, el.value.slice(0, start) + text + el.value.slice(end));
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.setSelectionRange(start + text.length, start + text.length);
  } else if (el instanceof HTMLElement && el.isContentEditable) {
    document.execCommand('insertText', false, text);
  }
}

/** Something that keeps its words out of the page: the terminal draws its own. */
export interface TextSurface {
  selected(): string;
  paste(text: string): void;
  selectAll(): void;
}
const surfaces = new WeakMap<Element, TextSurface>();
export const ownsItsText = (element: Element, surface: TextSurface): void => void surfaces.set(element, surface);
export function surfaceAt(target: EventTarget | null): TextSurface | undefined {
  for (let at = target instanceof Element ? target : null; at !== null; at = at.parentElement) {
    const surface = surfaces.get(at);
    if (surface !== undefined) return surface;
  }
  return undefined;
}

/** `selected` is the text captured at menu-open time. False: it didn't work, and
 * nothing was changed. */
export async function runMenuAction(id: MenuItemId, selected: string, surface?: TextSurface): Promise<boolean> {
  // Whoever has the keyboard now is meant, also if it is gone when the clipboard answers.
  const el = document.activeElement;
  if (id === 'selectAll') {
    if (surface !== undefined) surface.selectAll();
    else if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) el.select();
    else document.execCommand('selectAll');
    return true;
  }
  if (id === 'copy') return copyText(selected);
  if (id === 'cut') {
    if (!(await copyText(selected))) return false; // it would be gone for good
    replaceSelection(el, '');
    return true;
  }
  const clipboard = await readClipboard();
  const text = clipboard?.getData('text/plain') ?? '';
  if (clipboard === undefined) return false;
  if (surface !== undefined) {
    surface.paste(text);
    return text !== '';
  }
  if (el === null) return false;
  if (el instanceof HTMLElement) el.focus({ preventScroll: true });
  // The same as Ctrl+V: a box that takes pictures and files takes them from here too.
  const paste = new ClipboardEvent('paste', { clipboardData: clipboard, bubbles: true, cancelable: true });
  if (!el.dispatchEvent(paste)) return true;
  replaceSelection(el, text);
  return text !== '';
}
