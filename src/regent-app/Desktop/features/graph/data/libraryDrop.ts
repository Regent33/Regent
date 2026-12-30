// Files dropped on the window. The shell reports their paths; the engine reads
// the file itself, so nothing is copied through the page.
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open } from '@tauri-apps/plugin-dialog';
import { isTauri } from '@/shared/infrastructure/rpc/client';

type NativeDrop = { type: 'enter' | 'over' | 'leave' } | { type: 'drop'; paths: string[] };

/** What the Library reads (`regent-tools`, `library/source.rs`). */
const READS = ['md', 'markdown', 'txt', 'csv', 'html', 'htm', 'pdf', 'docx', 'pptx', 'xlsx', 'xlsm', 'xls', 'ods'];

export function watchDrops(onDragging: (over: boolean) => void, onPaths: (paths: string[]) => void): () => void {
  if (!isTauri()) return () => {};
  const listening = getCurrentWindow().listen<NativeDrop>('chat-file-drop', ({ payload }) => {
    onDragging(payload.type === 'enter' || payload.type === 'over');
    if (payload.type === 'drop' && payload.paths.length > 0) onPaths(payload.paths);
  });
  return () => void listening.then((stop) => stop());
}

/** The file a person picks, or nothing when they close the window. */
export async function pickFile(filterName: string): Promise<string | undefined> {
  const picked = await open({ multiple: false, filters: [{ name: filterName, extensions: READS }] });
  return typeof picked === 'string' ? picked : undefined;
}
