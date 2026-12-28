// The bytes of a file Regent made, over the shell's read-only `regent-artifact`
// scheme (src-tauri/src/artifact_scheme.rs): it serves files inside the
// artifacts folder and nothing else, eight megabytes at most in one answer.
import { isWindows } from '@/shared/infrastructure/platform';

const PIECE = 8 * 1024 * 1024;

/** The address of a file, or of a folder with a `/` after it. WebView2 serves a
 * custom scheme as `http://<scheme>.localhost`, the other systems as itself. */
export function fileUrl(rel: string, windows = isWindows()): string {
  const path = rel.split(/[\\/]/).map(encodeURIComponent).join('/');
  return `${windows ? 'http://regent-artifact.localhost' : 'regent-artifact://localhost'}/${path}`;
}

/** The bytes from `start` up to `end`, and how many the whole file has. The part
 * stands in the address: a `Range` header would need a question first (CORS). */
export async function readPart(rel: string, start: number, end: number): Promise<{ bytes: Uint8Array<ArrayBuffer>; total: number }> {
  const answer = await fetch(`${fileUrl(rel)}?part=${start}-${end - 1}`);
  // Nothing at that place: an empty file.
  if (answer.status === 416) return { bytes: new Uint8Array(), total: 0 };
  if (!answer.ok) throw new Error(await answer.text());
  const bytes = new Uint8Array(await answer.arrayBuffer());
  return { bytes, total: Number(answer.headers.get('content-range')?.split('/')[1] ?? bytes.length) };
}

/** Up to `limit` bytes from the start, piece by piece. */
export async function readStart(rel: string, limit: number): Promise<{ bytes: Uint8Array<ArrayBuffer>; total: number }> {
  const first = await readPart(rel, 0, Math.min(PIECE, limit));
  const size = Math.min(first.total, limit);
  if (first.bytes.length >= size) return first;
  const bytes = new Uint8Array(size);
  bytes.set(first.bytes);
  for (let at = first.bytes.length; at < size;) {
    const piece = await readPart(rel, at, Math.min(size, at + PIECE));
    if (piece.bytes.length === 0) throw new Error('the file changed while it was read');
    bytes.set(piece.bytes, at);
    at += piece.bytes.length;
  }
  return { bytes, total: first.total };
}
