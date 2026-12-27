import { expect, test } from 'bun:test';
import { classifyVoiceHealth } from '@/features/shell/viewmodels/useVoiceHealth';

import { CALL_PROTOCOL } from '@/shared/infrastructure/voice/protocol';

const warm = { asr: true, tts: true, warm: true, call_protocol: CALL_PROTOCOL };

// The status bar said "Voice ready" while no call and no hold-to-talk worked: an
// installed voice server from before was running, and the App can't use that one.
test('a voice server from another version is never ready', () => {
  expect(classifyVoiceHealth({ ...warm, agent: 'ready', call_protocol: CALL_PROTOCOL - 1 })).toBe('old');
  expect(classifyVoiceHealth({ asr: true, tts: true, warm: true })).toBe('old');
});

test('voice is ready only when engines and the Butler agent are ready', () => {
  expect(classifyVoiceHealth({ ...warm, agent: 'ready' })).toBe('ready');
  expect(classifyVoiceHealth({ ...warm, agent: 'warming up' })).toBe('warming');
});

test('a failed Butler agent prevents a false Voice ready state', () => {
  expect(classifyVoiceHealth({ ...warm, agent: "deacon didn't answer on stdio in 30s" })).toBe(
    'down',
  );
});

test('cold engines remain warming even if the agent is ready', () => {
  expect(classifyVoiceHealth({ ...warm, tts: false, warm: false, agent: 'ready' })).toBe(
    'warming',
  );
});

// ADR-041 §4.3: an absent additive field means an OLDER peer, so the caller
// degrades to the legacy contract (warm engines = ready) instead of pulsing
// amber forever against a voice server that predates the agent note.
test('an older voice server without the agent note degrades to the legacy contract', () => {
  expect(classifyVoiceHealth(warm)).toBe('ready');
});
