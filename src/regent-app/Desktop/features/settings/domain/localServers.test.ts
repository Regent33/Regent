import { describe, expect, test } from 'bun:test';
import { addOptions, isBaseUrl, localStatus, localWrite, serverFor, toLocalServer } from './localServers';

const row = {
  kind: 'llamacpp',
  label: 'llama.cpp (local)',
  name: 'llama.cpp server',
  provider: null,
  add_as: 'llamacpp',
  base_url: 'http://localhost:8080',
  running: false,
  models: [],
  start: 'llama-server -m <model.gguf>',
  load: null,
};

describe('servers you run', () => {
  test('a providers.local row parses, and junk does not', () => {
    const s = toLocalServer(row);
    expect(s?.provider).toBeUndefined();
    expect(s?.addAs).toBe('llamacpp');
    expect(s?.baseUrl).toBe('http://localhost:8080');
    expect(s?.load).toBeUndefined();
    expect(toLocalServer({ kind: 'llamacpp' })).toBeUndefined();
    expect(toLocalServer(null)).toBeUndefined();
  });

  test('not running says where it looked and how to start it', () => {
    const s = toLocalServer(row)!;
    expect(localStatus(s)).toBe(
      "llama.cpp server isn't running at http://localhost:8080. Start it with `llama-server -m <model.gguf>`.",
    );
  });

  test('running with nothing pulled says how to get a model; with models, nothing', () => {
    const ollama = toLocalServer({ ...row, name: 'Ollama', running: true, load: 'ollama pull llama3.2' })!;
    expect(localStatus(ollama)).toBe('Ollama is running but has no models yet. Get one: `ollama pull llama3.2`.');
    expect(localStatus({ ...ollama, models: ['llama3.2'] })).toBeUndefined();
  });

  test('a server not in config is added whole; a configured one only moves its URL', () => {
    const s = toLocalServer(row)!;
    expect(localWrite(s, 'http://localhost:8080')).toEqual({
      path: 'providers.llamacpp',
      value: { kind: 'llamacpp', base_url: 'http://localhost:8080' },
    });
    const configured = { ...s, provider: 'my-cpp' };
    expect(localWrite(configured, 'http://10.0.0.5:8080')).toEqual({
      path: 'providers.my-cpp.base_url',
      value: 'http://10.0.0.5:8080',
    });
  });

  test('every server you run not in config is choosable in the provider picker', () => {
    const cpp = toLocalServer(row)!;
    const ollama = toLocalServer({ ...row, kind: 'ollama', label: 'Ollama (local)', provider: 'ollama' })!;
    expect(addOptions([cpp, ollama])).toEqual([{ value: 'local:llamacpp', label: 'llama.cpp (local) · add' }]);
    expect(serverFor([cpp, ollama], 'ollama')?.kind).toBe('ollama');
    expect(serverFor([cpp, ollama], 'openrouter')).toBeUndefined();
  });

  test('only an http(s) URL is accepted as a base URL', () => {
    expect(isBaseUrl('http://localhost:1234')).toBe(true);
    expect(isBaseUrl(' https://box.lan/v1 ')).toBe(true);
    expect(isBaseUrl('localhost:1234')).toBe(false);
    expect(isBaseUrl('file:///etc')).toBe(false);
    // One pasted into the middle of another.
    expect(isBaseUrl('http://localhohttp://127.0.0.1:5415/v1st:8080')).toBe(false);
  });
});
