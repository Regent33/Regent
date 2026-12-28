// A getUserMedia failure is named for what fixes it — an unplugged or busy
// device is never reported as "access denied".
import { describe, expect, test } from 'bun:test';
import { mediaFailure, mediaFailureMessage } from './mediaAccess';

const err = (name: string) => new DOMException('x', name);

describe('mediaFailure', () => {
  test('a privacy block is "blocked"', () => {
    expect(mediaFailure(err('NotAllowedError'))).toBe('blocked');
    expect(mediaFailure(err('SecurityError'))).toBe('blocked');
  });

  test('no device, or a saved device that is gone, is "missing"', () => {
    expect(mediaFailure(err('NotFoundError'))).toBe('missing');
    expect(mediaFailure(err('OverconstrainedError'))).toBe('missing');
  });

  test('a device another app holds is "busy"', () => {
    expect(mediaFailure(err('NotReadableError'))).toBe('busy');
    expect(mediaFailure(err('AbortError'))).toBe('busy');
  });

  test('anything else is "other", never "blocked"', () => {
    expect(mediaFailure(new Error('boom'))).toBe('other');
    expect(mediaFailure(undefined)).toBe('other');
    expect(mediaFailure('NotAllowedError')).toBe('other');
  });
});

test('every kind and failure has its own message', () => {
  const seen = new Set<string>();
  for (const kind of ['microphone', 'camera'] as const) {
    for (const failure of ['blocked', 'missing', 'busy', 'other'] as const) {
      const message = mediaFailureMessage(kind, failure);
      expect(message.length).toBeGreaterThan(10);
      seen.add(message);
    }
  }
  expect(seen.size).toBe(8);
});
