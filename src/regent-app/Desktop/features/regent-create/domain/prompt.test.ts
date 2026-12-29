import { expect, test } from 'bun:test';
import { createPrompt, editPrompt, historyItems, sizePrompt } from './prompt';

test('a new brief goes through /create, and a typed command is left alone', () => {
  expect(createPrompt('  a 6 s logo sting ')).toBe('/create a 6 s logo sting');
  expect(createPrompt('/create from a.html as mockup')).toBe('/create from a.html as mockup');
});

test('a chosen kind goes into the brief in plain words; Auto adds nothing', () => {
  expect(createPrompt('a 6 s logo sting', 'motion')).toBe('/create a 6 s logo sting (make it a motion)');
  expect(createPrompt(' a pricing page ', 'mockup')).toBe('/create a pricing page (make it a mockup)');
  expect(createPrompt('a signup flow', undefined)).toBe('/create a signup flow');
  // A typed command already says what it wants.
  expect(createPrompt('/create from a.html as mockup', 'motion')).toBe('/create from a.html as mockup');
});

test('an edit names the project and what to do with it', () => {
  const text = editPrompt('logo-sting', 'make the title bigger');
  expect(text).toContain('"logo-sting"');
  expect(text).toContain('make the title bigger');
  expect(text).toContain('create_project');
  expect(text).toContain('load_tools');
  expect(sizePrompt('logo-sting', 1080, 1920)).toContain('1080x1920');
  // Every re-prompt starts from the same sentence, so the page can show only
  // what the person asked when it reads history back.
  for (const p of [text, sizePrompt('a', 2, 2)]) {
    expect(p.startsWith('Change the Regent Create project')).toBe(true);
  }
});

test('history shows what the person typed, not the instructions around it', () => {
  const expanded = '/create a logo sting'; // the deacon stores its rewrite, which opens with this sentence:
  const stored = 'Make a Regent Create project from: a logo sting\n\n1. load_tools(["create_project","export_project"]), then read it.';
  const rows = [
    { role: 'user', text: stored },
    { role: 'assistant', text: 'Made Logo sting, a motion.' },
    { role: 'user', text: editPrompt('logo-sting', 'bigger title') },
    { role: 'tool', text: 'ignored' },
    { role: 'assistant', text: '' },
  ];
  expect(historyItems(rows)).toEqual([
    { kind: 'user', text: 'a logo sting' },
    { kind: 'assistant', text: 'Made Logo sting, a motion.', streaming: false },
    { kind: 'user', text: 'bigger title' },
  ]);
  expect(expanded).toContain('logo sting');
  // The kind the person picked is not their words either.
  const picked = 'Make a Regent Create project from: a logo sting (make it a motion)\n\n1. load_tools(["create_project"]), then.';
  expect(historyItems([{ role: 'user', text: picked }])).toEqual([{ kind: 'user', text: 'a logo sting' }]);
});
