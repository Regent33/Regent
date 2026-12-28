// External-link seam: system browser via the opener plugin inside the shell,
// window.open in a plain browser. http(s) only — never navigate the app.
import { invoke } from '@tauri-apps/api/core';
import { openUrl, revealItemInDir } from '@tauri-apps/plugin-opener';
import { isTauri } from '@/shared/infrastructure/rpc/client';

export function openExternal(href: string | undefined): void {
  if (href === undefined || !/^https?:\/\//.test(href)) return;
  if (isTauri()) void openUrl(href);
  else window.open(href, '_blank', 'noreferrer');
}

/** Show a file in its folder (Explorer, Finder). Allowed by the opener
 * plugin's reveal permission; a no-op outside the shell. */
export function revealInFolder(path: string): void {
  if (isTauri()) void revealItemInDir(path);
}

/** A chat path's Ctrl+click: the shell opens it with its default app unless
 * it is a program, script, folder or sealed Regent file (chat_paths.rs), and
 * reveals it in its folder when `reveal`. A no-op outside the shell. */
export function openChatPath(path: string, reveal: boolean): void {
  if (!isTauri()) return;
  invoke('open_chat_path', { path, reveal }).catch((e: unknown) => {
    console.warn('[path link] could not open', path, e);
  });
}

/** A file Regent made, in the program the computer opens it with. What could run
 * (a script, a program) is only shown in its folder: the shell decides that. */
export async function openMade(path: string): Promise<void> {
  if (!isTauri()) return;
  const opened = await invoke<boolean>('open_chat_path', { path, reveal: false }).catch(() => false);
  if (!opened) revealInFolder(path);
}

/** Jump straight to Windows' mic or camera privacy page — the only fix for a
 * "blocked" once the shell grants Regent's own UI (media_permissions.rs).
 * Both pages are scoped in capabilities/default.json; no-op off the shell. */
export function openPrivacySettings(kind: 'microphone' | 'camera'): void {
  if (!isTauri()) return;
  void openUrl(kind === 'camera' ? 'ms-settings:privacy-webcam' : 'ms-settings:privacy-microphone');
}
