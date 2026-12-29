import { describe, expect, test } from 'bun:test';
import { watchFileDrop, type NativeDrop } from './fileDrop';

function harness() {
  const target = new EventTarget();
  const received: File[][] = [];
  const errors: string[] = [];
  const dragging: boolean[] = [];
  const reading: boolean[] = [];
  let native: (event: NativeDrop) => void = () => {};
  let reads = 0;
  let detached = false;
  let enabled = true;
  const stop = watchFileDrop(
    target,
    {
      enabled: () => enabled,
      onFiles: (files) => received.push([...files]),
      onError: (error) => errors.push(error),
      onDragging: (value) => dragging.push(value),
      onReading: (value) => reading.push(value),
    },
    {
      listen: async (handler) => {
        native = handler;
        return () => {
          detached = true;
        };
      },
      read: async (path) => {
        reads++;
        if (path.endsWith('broken.pdf')) throw new Error('File is unavailable');
        return new File([new Uint8Array([0, 255, 42])], path.split(/[\\/]/).pop()!);
      },
    },
  );
  return {
    target,
    received,
    errors,
    dragging,
    reading,
    stop,
    emit: (event: NativeDrop) => native(event),
    disable: () => {
      enabled = false;
    },
    get reads() {
      return reads;
    },
    get detached() {
      return detached;
    },
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('chat file drops', () => {
  test('native drops retain every extension and exact binary contents', async () => {
    const h = harness();
    h.emit({ type: 'enter' });
    expect(h.dragging.at(-1)).toBe(true);
    h.emit({ type: 'drop', paths: ['C:\\report.pdf', 'C:\\photo.png', 'C:\\notes.xyz', 'C:\\README'] });
    expect(h.reading.at(-1)).toBe(true);
    await settle();
    expect(h.received.flat().map((file) => file.name)).toEqual([
      'report.pdf',
      'photo.png',
      'notes.xyz',
      'README',
    ]);
    expect([...new Uint8Array(await h.received[0]![0]!.arrayBuffer())]).toEqual([0, 255, 42]);
    expect(h.dragging.at(-1)).toBe(false);
    expect(h.reading.at(-1)).toBe(false);
    h.stop();
  });

  test('a failed file reports an error and does not discard the other files', async () => {
    const h = harness();
    h.emit({ type: 'drop', paths: ['C:\\broken.pdf', 'C:\\good.zip'] });
    await settle();
    expect(h.errors.join(' ')).toContain('File is unavailable');
    expect(h.received.flat().map((file) => file.name)).toEqual(['good.zip']);
    h.stop();
  });

  test('disabled drops never read files', async () => {
    const h = harness();
    h.disable();
    h.emit({ type: 'drop', paths: ['C:\\private.txt'] });
    await settle();
    expect(h.reads).toBe(0);
    h.stop();
  });

  test('unmount discards pending reads and releases a late subscription', async () => {
    const h = harness();
    h.emit({ type: 'drop', paths: ['C:\\report.pdf'] });
    h.stop();
    await settle();
    expect(h.received).toHaveLength(0);
    expect(h.detached).toBe(true);
  });

  test('native mode prevents browser navigation without attaching the same drop twice', async () => {
    const h = harness();
    const drop = new Event('drop', { cancelable: true });
    Object.defineProperty(drop, 'dataTransfer', {
      value: { types: ['Files'], files: [new File(['x'], 'x.txt')] },
    });
    h.target.dispatchEvent(drop);
    await settle();
    expect(drop.defaultPrevented).toBe(true);
    expect(h.received).toHaveLength(0);
    h.stop();
  });
});

test('browser drops attach file bytes without requiring a native shell', async () => {
  const target = new EventTarget();
  const files: File[] = [];
  const stop = watchFileDrop(target, {
    enabled: () => true,
    onFiles: (picked) => files.push(...picked),
    onError: () => {},
    onDragging: () => {},
  });
  const drop = new Event('drop', { cancelable: true });
  Object.defineProperty(drop, 'dataTransfer', {
    value: {
      types: ['Files'],
      files: [new File(['archive'], 'archive.zip')],
    },
  });
  target.dispatchEvent(drop);
  expect(drop.defaultPrevented).toBe(true);
  expect(files.map((file) => file.name)).toEqual(['archive.zip']);
  expect(await files[0]!.text()).toBe('archive');
  stop();
});

test('text-only drags retain native text editing behavior', () => {
  const h = harness();
  const drop = new Event('drop', { cancelable: true });
  Object.defineProperty(drop, 'dataTransfer', { value: { types: ['text/plain'], files: [] } });
  h.target.dispatchEvent(drop);
  expect(drop.defaultPrevented).toBe(false);
  expect(h.reads).toBe(0);
  h.stop();
});
