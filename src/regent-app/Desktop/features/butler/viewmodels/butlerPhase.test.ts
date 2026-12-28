import { expect, test } from 'bun:test';
import { type ButlerState, initialButlerState } from '@/features/butler/domain/phase';
import type { SinkDeps } from './butlerSinks';
import { makeSetPhase } from './butlerPhase';

const card = { id: 'q1', questions: [] } as unknown as ButlerState['question'];

function stage(reply: string) {
  let state: ButlerState = { ...initialButlerState, phase: 'speaking', question: card };
  const ref = <T>(current: T) => ({ current });
  const setPhase = makeSetPhase({
    isCancelled: () => false,
    setState: (u: ButlerState | ((s: ButlerState) => ButlerState)) => {
      state = typeof u === 'function' ? u(state) : u;
    },
    markDiagramReady: () => undefined,
    analyserRef: ref(null),
    heardRef: ref('run it'),
    fullReplyRef: ref(reply),
    prevPhaseRef: ref('speaking'),
    specShownRef: ref(false),
    visualExpectedRef: ref(false),
    mapOpenRef: ref(false),
  } as unknown as SinkDeps);
  return { setPhase, state: () => state };
}

// The engine gives up on a card after 30 s. The turn ended, but its card stayed
// up with buttons that did nothing (live, 2026-12-22).
test('a card goes with the turn that asked it, with or without a reply', () => {
  for (const reply of ['The action was blocked.', '']) {
    const s = stage(reply);
    s.setPhase('listening');
    expect(s.state().question).toBeNull();
  }
});

test('a card stays up while its own question is read aloud', () => {
  const s = stage('');
  s.setPhase('speaking');
  expect(s.state().question).toBe(card);
});
