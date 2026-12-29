import { expect, test } from 'bun:test';
import { type ButlerState, initialButlerState } from '@/features/butler/domain/phase';
import type { SinkDeps } from './butlerSinks';
import { createButlerSinks } from './butlerSinks';
import { liveCaptions } from '@/features/butler/data/liveCaptions';
import { diagramIn } from './callDiagram';

const ant = { id: 'https://x.org/ant.jpg', kind: 'image' as const, url: 'https://x.org/ant.jpg', title: 'Ant', host: 'x.org' };
const REPLY = 'An ant has three body parts. The head holds its eyes. The thorax carries six legs. The abdomen holds its stomach.';

function call() {
  let state: ButlerState = initialButlerState;
  const ref = <T>(current: T) => ({ current });
  const sinks = createButlerSinks({
    isCancelled: () => false,
    setState: (u: ButlerState | ((s: ButlerState) => ButlerState)) => {
      state = typeof u === 'function' ? u(state) : u;
    },
    markDiagramReady: () => undefined,
    onExit: () => undefined,
    analyserRef: ref(null),
    heardRef: ref(''),
    fullReplyRef: ref(''),
    prevPhaseRef: ref('listening'),
    specShownRef: ref(false),
    visualGateRef: ref(null),
    visualDecisionRef: ref(false),
    visualExpectedRef: ref(false),
    mapOpenRef: ref(false),
  } as unknown as SinkDeps);
  const turn = async (heard: string, shows?: typeof ant, reply = REPLY) => {
    sinks.setPhase('thinking');
    sinks.setHeard(heard);
    if (shows) sinks.setMedia?.(shows);
    sinks.setReply(reply);
    sinks.setPhase('speaking');
    await sinks.finalizeVisual();
    sinks.setPhase('listening');
    return state;
  };
  return { turn, sinks, now: () => state };
}

// "Explain ... with a picture" used to end with its own sentences drawn in
// boxes over the middle, or with nothing at all (live, 2026-12-22).
test('a picture Regent shows is the answer: no made-up diagram, and it stays', async () => {
  const { turn } = call();
  const after = await turn('explain the parts of an ant with a picture', ant);
  expect(after.presentation.kind).toBe('windows');
  expect(after.content).toEqual([ant]);
});

test('the talk moving on gives the middle back to the voice; the card is kept', async () => {
  const { turn } = call();
  await turn('show me an ant', ant);
  const after = await turn('thanks, that helps');
  expect(after.presentation.kind).toBe('voice');
  expect(after.content).toEqual([ant]);
});

// The model forgot to close its diagram block: nothing was drawn, and the
// answer went missing with it (owner, 2026-12-22).
test('a diagram block left open is still drawn, and its words are kept', async () => {
  const { turn } = call();
  const spec = '{"type":"flow","title":"Ant","nodes":["Head","Thorax"],"edges":[{"from":"Head","to":"Thorax"}]}';
  const after = await turn('explain the parts of an ant', undefined, `\`\`\`json\n${spec}\n\n${REPLY}`);
  expect(after.presentation.kind).toBe('diagram');
  expect(after.log.at(-1)).toEqual({ who: 'regent', text: REPLY });
});

test('the first letters of a block are neither a diagram nor an answer without one', () => {
  for (const early of ['```json\n{', '```json\n{"ty', '{"type":"fl', '```json\n{"type":"flow","title":"A']) expect(diagramIn(early)).toBeUndefined();
  for (const none of ['An ant has', '', '{ one } and more']) expect(diagramIn(none)).toBeNull();
});

test('a diagram goes up with its first piece and grows; put away, it stays away', () => {
  const { sinks, now } = call();
  const whole = `\`\`\`json\n{"type":"flow","title":"Ant","nodes":[{"id":"a","label":"Head"},{"id":"b","label":"Thorax"}],"edges":[{"from":"a","to":"b"}]}\n\`\`\`\n${REPLY}`;
  const upTo = (piece: string) => sinks.setReply(whole.slice(0, whole.indexOf(piece) + piece.length));
  const labels = () => {
    const { presentation: p } = now();
    return p.kind === 'diagram' ? (p.spec as { nodes: { label: string }[] }).nodes.map((n) => n.label) : p.kind;
  };
  sinks.setPhase('thinking');
  sinks.setHeard('explain the parts of an ant');
  upTo('"title":"A');
  expect(labels()).toBe('voice');
  upTo('"Head"}');
  expect(labels()).toEqual(['Head']);
  upTo('"Thorax"}');
  expect(labels()).toEqual(['Head', 'Thorax']);
  sinks.setReply(whole);
  const { presentation } = now();
  sinks.setReply(`${whole} More.`);
  expect(now().presentation).toBe(presentation); // no news, so nothing is drawn anew
});

test('on a live call a greeting is never answered with a diagram', () => {
  const { sinks, now } = call();
  const live = liveCaptions(sinks);
  live.setHeard('Hi, how are you?');
  live.setDrawn?.('```json\n{"type":"flow","title":"Mood","nodes":[{"id":"a","label":"Good"},{"id":"b","label":"Great"}],"edges":[{"from":"a","to":"b"}]}\n```');
  expect(now().presentation.kind).toBe('voice');
});

test('on a live call the page shows what the model puts there, until an answer without', () => {
  const { sinks, now } = call();
  const live = liveCaptions(sinks);
  live.setHeard('How does a seed grow?');
  live.setDrawn?.('```json\n{"type":"flow","title":"Seed","nodes":[{"id":"a","label":"Seed"},{"id":"b","label":"Plant"}],"edges":[{"from":"a","to":"b"}]}\n```');
  live.setReply('It drinks first.');
  expect(now().presentation.kind).toBe('diagram');
  live.setPhase('listening');
  expect(now().presentation.kind).toBe('diagram');
  expect(now().log.map((l) => l.text)).toEqual(['How does a seed grow?', 'It drinks first.']);
  const next = liveCaptions(sinks);
  next.setHeard('Thanks!');
  next.setReply('Any time.');
  next.setPhase('listening');
  expect(now().presentation.kind).toBe('voice');
});
