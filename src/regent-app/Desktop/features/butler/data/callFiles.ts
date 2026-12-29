// A picture or file handed to Regent on a call: dropped, pasted or picked. It
// goes to the voice server at once, which stages it with the call's own engine,
// so it is there before the question is. The next thing you say or type takes it
// along, and a picture then stands on the page while Regent talks about it.
import { MAX_ATTACH_BYTES } from '@/app/config/attachments';
import type { ContentItem } from '@/features/butler/domain/content';
import { lookCopy } from '@/features/butler/data/lookCopy';
import { callHeaders, liveModel } from '@/features/butler/data/speechClient';
import { withAttachmentIds } from '@/features/chat/data/attachmentNames';
import { t } from '@/shared/i18n/t';
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { attachmentLabel } from '@/shared/kernel/attachmentName';
import { forgetLocalPreview, localPreview, looksLikeImage, rememberLocalPreview, settleLocalPreviews } from '@/shared/state/localPreviews';
import { createStore, useStore } from '@/shared/state/store';

interface Waiting {
  /** Not said anything about yet. Each has a name of its own. */
  readonly files: readonly File[];
  readonly problem?: string;
}

const store = createStore<Waiting>({ files: [] });
export const useCallFiles = (): Waiting => useStore(store, (s) => s);
export const waitingFiles = (): Waiting => store.getState();
const sending = new Set<Promise<void>>();

/** Settles once every file added so far is with the voice server. */
export const filesSent = async (): Promise<void> => void (await Promise.all(sending));
export const filesInFlight = (): boolean => sending.size > 0;

/** Said for a while, then gone: nothing else would take it away. */
export function fileProblem(problem: string): void {
  store.setState({ problem });
  setTimeout(() => {
    if (store.getState().problem === problem) store.setState({ problem: undefined });
  }, 8_000);
}

const post = async (route: string, name: string, body?: Blob): Promise<Response> =>
  fetch(`${SPEECH_URL}${route}?name=${encodeURIComponent(name)}`, {
    method: 'POST',
    headers: await callHeaders(body && { 'content-type': body.type || 'application/octet-stream' }),
    body,
    signal: AbortSignal.timeout(30_000),
  });

async function send(file: File): Promise<void> {
  let problem: string = t().butler.files.failed(attachmentLabel(file.name));
  try {
    const res = await post('/call/file', file.name, file);
    if (res.ok) {
      // A live model looks at it itself. Without its copy, Regent looks for it.
      const look = liveModel() !== null && looksLikeImage(file) ? await lookCopy(file) : undefined;
      if (look) await post('/call/file/look', file.name, look).catch(() => undefined);
      return;
    }
    const said = (await res.json().catch(() => ({}))) as { error?: string };
    if (said.error) problem = said.error;
  } catch {
    // The server is not there: said below.
  }
  letGo(file.name);
  fileProblem(problem);
}

export function addCallFiles(picked: readonly File[]): void {
  const fit = picked.filter((file) => file.size <= MAX_ATTACH_BYTES);
  const files = withAttachmentIds(fit);
  store.setState((s) => ({ files: [...s.files, ...files], problem: undefined }));
  if (fit.length < picked.length) fileProblem(t().chat.composer.attachTooBig);
  for (const file of files) {
    void rememberLocalPreview(file.name, file);
    const task: Promise<void> = send(file).finally(() => sending.delete(task));
    sending.add(task);
  }
}

function letGo(name: string): void {
  forgetLocalPreview(name);
  store.setState((s) => ({ files: s.files.filter((file) => file.name !== name) }));
}

/** Taken back before anything was said about it. */
export function removeCallFile(name: string): void {
  letGo(name);
  // One still on its way is taken back once it has arrived.
  void filesSent().then(() => post('/call/file/remove', name)).catch(() => undefined);
}

/** A turn took these along: they wait no more, and the pictures go on the page. */
export function filesTaken(names: unknown): ContentItem[] {
  if (!Array.isArray(names)) return [];
  const taken = store.getState().files.filter((file) => names.includes(file.name));
  if (taken.length === 0) return [];
  store.setState((s) => ({ files: s.files.filter((file) => !taken.includes(file)) }));
  const items = taken.flatMap((file): ContentItem[] => {
    const seen = localPreview(file.name);
    return seen ? [{ id: seen.url, kind: 'image', url: seen.url, title: attachmentLabel(file.name), host: t().butler.files.yours }] : [];
  });
  settleLocalPreviews(taken.map((file) => file.name));
  return items;
}

/** The call is over: what was never asked about goes with it. */
export function forgetCallFiles(): void {
  for (const file of store.getState().files) forgetLocalPreview(file.name);
  store.setState({ files: [], problem: undefined });
}
