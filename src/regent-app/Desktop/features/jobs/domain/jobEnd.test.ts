import { expect, test } from 'bun:test';
import { jobEnd } from '../../../../../shared/contracts/jobEnd';

// A job that was checked for the first time stood there as a warning: neither
// the App nor the terminal had ever heard 'succeeded' (2026-12-31).
test('only good news, and what nobody can tell, is called finished', () => {
  for (const state of ['succeeded', 'inconclusive', 'finished', undefined]) {
    expect(jobEnd(state)).toBe('finished');
  }
  for (const state of ['failed', 'stuck', 'timed_out', 'cancelled', 'interrupted']) {
    expect(jobEnd(state)).toBe(state);
  }
});
