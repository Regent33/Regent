// A block the model opened and forgot to close: its answer landed inside the
// block, so Butler drew nothing and said nothing (owner, 2026-12-22).
import { describe, expect, test } from 'bun:test';
import { extractPresentSpec, stripPresentTail } from './presentSpec';

const SPEC = '{"type":"flow","title":"Tea","nodes":["Boil","Pour"],"edges":[{"from":"Boil","to":"Pour"}]}';
const WORDS = 'First you boil the water. Then you pour it.';

describe('a diagram block the model never closed', () => {
  test('is drawn, and the words after it are the answer', () => {
    const { spec, text } = extractPresentSpec(`\`\`\`json\n${SPEC}\n\n${WORDS}`);
    expect(spec?.type).toBe('flow');
    expect(text.trim()).toBe(WORDS);
  });

  test('shows its words in the live caption, with no JSON', () => {
    expect(stripPresentTail(`\`\`\`json\n${SPEC}\nFirst you`)).toBe('First you');
  });

  test('keeps the words when the fence comes late, after them', () => {
    const { spec, text } = extractPresentSpec(`\`\`\`json\n${SPEC}\n${WORDS}\n\`\`\``);
    expect(spec?.type).toBe('flow');
    expect(text.trim()).toBe(WORDS);
  });

  test('keeps words said before the block too', () => {
    const { text } = extractPresentSpec(`Here it is. \`\`\`present\n${SPEC}\n${WORDS}`);
    expect(text).toContain('Here it is.');
    expect(text).toContain(WORDS);
    expect(text).not.toContain('"type"');
  });

  test('leaves other code blocks alone', () => {
    const reply = '```json\n{"port":8000}\nthat is the config.\n```\nDone.';
    expect(extractPresentSpec(reply)).toEqual({ spec: null, text: reply });
  });

  test('stays blank while the block is still being written', () => {
    expect(stripPresentTail(`\`\`\`json\n${SPEC}`)).toBe('');
    expect(stripPresentTail(`\`\`\`json\n${SPEC}\n`)).toBe('');
  });
});
