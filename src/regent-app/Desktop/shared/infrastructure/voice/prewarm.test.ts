import { expect, test } from 'bun:test';
import { voicePrewarm, setVoicePrewarm } from './prewarm';

test('the speech models sleep until the owner wants them ready', () => {
  const before = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  const store = new Map<string, string>();
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: {
    getItem: (name: string) => store.get(name),
    setItem: (name: string, value: string) => store.set(name, value),
  } });
  try {
    expect(voicePrewarm()).toBe(false);
    expect(setVoicePrewarm(true)).toBe(true);
    expect(voicePrewarm()).toBe(true);
    expect(setVoicePrewarm(false)).toBe(true);
    expect(voicePrewarm()).toBe(false);
  } finally {
    if (before) Object.defineProperty(globalThis, 'localStorage', before);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});
