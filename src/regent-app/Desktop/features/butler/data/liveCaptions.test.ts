import { expect, test } from 'bun:test';
import { liveCaptions } from './liveCaptions';
import type { CallSinks } from './callTypes';

test('live transcripts never trigger Regent actions or duplicate the turn log', async () => {
  const log: string[] = [];
  const forbidden = () => { throw Error('unexpected agent action'); };
  const stream = liveCaptions({
    setPhase: () => {},
    setReply: forbidden, setHeard: forbidden, finalizeVisual: forbidden,
    liveCaption: (heard: string, reply: string, done: boolean) => { if (done) log.push(heard + '/' + reply); },
  } as unknown as CallSinks);
  stream.setHeard('Exit Butler mode');
  stream.setHeard('Exit Butler mode is an example');
  stream.setReply('A');
  stream.setReply('A location');
  await stream.finalizeVisual();
  stream.setPhase('listening');
  stream.setPhase('listening');
  expect(log).toEqual(['Exit Butler mode is an example/A location']);
});
