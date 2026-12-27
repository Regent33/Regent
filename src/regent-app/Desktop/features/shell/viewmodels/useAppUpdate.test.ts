import { expect, test } from 'bun:test';
import { type Step, runDownload, runOpen } from './useAppUpdate';

/** Every step the card goes through, starting from the offer. */
function watch(): { steps: Step[]; set: (next: (was: Step) => Step) => void } {
  const steps: Step[] = [{ at: 'offer' }];
  return { steps, set: (next) => void steps.push(next(steps[steps.length - 1] ?? { at: 'offer' })) };
}

test('a download counts up, and then waits for a second click', async () => {
  const { steps, set } = watch();
  await runDownload(set, async (percent) => {
    percent(40);
    percent(100);
    return '0.3.0';
  });
  expect(steps).toEqual([
    { at: 'offer' },
    { at: 'downloading', percent: 0 },
    { at: 'downloading', percent: 40 },
    { at: 'downloading', percent: 100 },
    { at: 'ready', version: '0.3.0' },
  ]);
});

test('a cancelled download is an offer again, also when one last number comes late', async () => {
  const { steps, set } = watch();
  let late: (percent: number) => void = () => {};
  await runDownload(set, (percent) => {
    late = percent;
    return Promise.reject('cancelled');
  });
  late(50);
  expect(steps[steps.length - 1]).toEqual({ at: 'offer' });
});

test('a problem is kept by its name, and one it does not know counts as the connection', async () => {
  const { steps, set } = watch();
  await runDownload(set, () => Promise.reject('mismatch'));
  expect(steps[steps.length - 1]).toEqual({ at: 'failed', problem: 'mismatch' });
  await runDownload(set, () => Promise.reject(new Error('command not found')));
  expect(steps[steps.length - 1]).toEqual({ at: 'failed', problem: 'network' });
});

test('opening Setup says so, and says when it did not open', async () => {
  const { steps, set } = watch();
  await runOpen(set, () => Promise.resolve());
  expect(steps.slice(1)).toEqual([{ at: 'opening' }]);
  await runOpen(set, () => Promise.reject('open'));
  expect(steps[steps.length - 1]).toEqual({ at: 'failed', problem: 'open' });
});
