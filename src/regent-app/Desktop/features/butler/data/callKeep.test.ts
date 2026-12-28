import { afterEach, expect, test } from 'bun:test';
import { callKeep, decideKeep, dropKeep, keepLine } from './callKeep';

const save = { id: 'pw_1', content: 'Always takes the earliest train' };
afterEach(() => dropKeep());

test('it stays while he goes on, and goes with your next words or an answer aloud', () => {
  keepLine({ keep: save });
  keepLine({}); // audio, captions
  keepLine({ heard: '  ' }); // only a noise
  expect(callKeep()).toEqual(save);
  keepLine({ heard: 'And tomorrow?' });
  expect(callKeep()).toBeNull();
  keepLine({ keep: save });
  keepLine({ keep: null });
  expect(callKeep()).toBeNull();
  keepLine({ keep: { id: 7 } });
  expect(callKeep()).toBeNull();
});

test('a tap answers that very one, and comes back when it was lost', async () => {
  const sent: unknown[] = [];
  const send = (arrives: boolean) => async (answer: unknown) => {
    sent.push(answer);
    return arrives;
  };
  keepLine({ keep: save });
  await decideKeep(true, send(true));
  expect(sent).toEqual([
    { questionnaire_id: 'pw_1', answers: [['remember', { kind: 'confirmed', yes: true }]], cancelled: false },
  ]);
  expect(callKeep()).toBeNull();
  keepLine({ keep: save });
  await decideKeep(false, send(false));
  expect(callKeep()).toEqual({ ...save, lost: true });
});
