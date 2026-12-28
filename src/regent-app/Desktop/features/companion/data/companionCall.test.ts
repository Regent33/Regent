import { describe, expect, test } from 'bun:test';
import { type CompanionCall, openFor } from './companionCall';

const fakeCall = () => {
  const call = { closed: 0, close: () => void (call.closed += 1) };
  return call as unknown as CompanionCall & { closed: number };
};

describe('a call opened for a session', () => {
  test('is kept while the session is live', async () => {
    const live = new AbortController();
    const call = fakeCall();
    expect(await openFor(live.signal, async () => call)).toBe(call);
    expect(call.closed).toBe(0);
  });

  test('Esc while it opened: closed as it arrives, never kept (live, 2026-10-20)', async () => {
    const session = new AbortController();
    const call = fakeCall();
    let arrive: (c: CompanionCall) => void = () => undefined;
    const opening = openFor(session.signal, () => new Promise<CompanionCall>((r) => (arrive = r)));
    session.abort(); // Esc, while the engine and mic were still opening
    arrive(call);
    expect(await opening).toBeNull();
    expect(call.closed).toBe(1); // its mic and audio go with it
  });
});

test('a fast typed turn waits for the first screen grant and survives a refused share', async () => {
  const session = new AbortController();
  const call = fakeCall();
  let ready!: (ok: boolean) => void;
  const share = new Promise<boolean>((resolve) => { ready = resolve; });
  let delivered = false;
  const opening = openFor(session.signal, async () => call, share).then((result) => {
    delivered = true;
    return result;
  });
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(delivered).toBe(false);
  ready(false);
  expect(await opening).toBe(call);
});
