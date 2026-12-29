import { expect, test } from 'bun:test';
import { findMcpTools, parseServer, parseTools, presetServer, serverPreview, type McpDraft, toolChoice } from './mcp';

const draft: McpDraft = {
  name: 'docs-test', transport: 'http', target: 'https://example.org/mcp', args: '[]', tools: '',
};

test('a tool is found by its name in plain words or by what it does', () => {
  const list = [
    { name: 'create_pull_request', about: 'Opens a change for review.', reads: false },
    { name: 'list_issues', about: 'Lists what people reported.', reads: true },
  ];
  const found = (typed: string) => findMcpTools(list, typed).map((tool) => tool.name);
  expect(found('')).toEqual(['create_pull_request', 'list_issues']);
  expect(found(' Pull request ')).toEqual(['create_pull_request']);
  expect(found('list_issues')).toEqual(['list_issues']);
  expect(found('reported')).toEqual(['list_issues']);
  expect(found('blender')).toEqual([]);
});

test('HTTP servers require HTTPS outside loopback and reject URL credentials, queries and fragments', () => {
  for (const target of ['https://example.org/mcp', 'http://localhost:8000/mcp', 'http://127.0.0.1/', 'http://[::1]']) {
    expect(parseServer({ ...draft, target })).toEqual({
      ok: true, value: { name: 'docs-test', url: target, allow_tools: [], allow_chat: false },
    });
  }
  for (const target of ['http://127.0.0.2/', 'http://example.org', 'http://localhost.example.org', 'https://user@example.org',
    'https://example.org?', 'https://example.org#', 'https://example.org?k=x', 'ftp://example.org',
    'https://@example.org', 'https://example.org/api-key/value']) {
    expect(parseServer({ ...draft, target }).ok).toBe(false);
  }
});

test('stdio takes an absolute path and literal JSON string arguments without credentials', () => {
  const server = { ...draft, transport: 'stdio' as const, target: 'C:\\MCP Tools\\docs.exe', args: '["--foo","a b"]' };
  expect(parseServer(server)).toMatchObject({
    ok: true, value: { command: server.target, args: ['--foo', 'a b'], allow_chat: false },
  });
  expect(parseServer({ ...server, target: '/usr/bin/docs' }).ok).toBe(true);
  for (const target of ['docs', './docs', 'C:relative', '\\\\server\\docs.exe']) {
    expect(parseServer({ ...server, target }).ok).toBe(false);
  }
  for (const args of ['{}', '[1]', '[null]', 'oops', '["--token","REDACTED"]', '["hello\\u202e"]']) {
    expect(parseServer({ ...server, args }).ok).toBe(false);
  }
});

test('the server namespace and allowlist never silently broaden a malformed choice', () => {
  for (const name of ['UPPER', 'a__b', '-tools', '_', 'a'.repeat(33)]) expect(parseServer({ ...draft, name }).ok).toBe(false);
  expect(parseTools('')).toEqual({ ok: true, value: [] });
  expect(parseTools('Read_doc, find-x, find-x')).toEqual({ ok: true, value: ['Read_doc', 'find-x'] });
  for (const invalid of [',', 'read,,write', '*', 'two words', 'a'.repeat(62)]) {
    expect(parseTools(invalid).ok).toBe(false);
  }
});

test('presets only add verified available endpoints and never infer authorization', () => {
  const preset = { id: 'docs', label: 'Docs', url: draft.target, status: 'available', docs: 'https://example.org' };
  expect(presetServer(preset)).toMatchObject({ name: 'docs', url: draft.target, allow_chat: false });
  for (const status of ['coming_later', 'authorization_required', 'unknown']) {
    expect(presetServer({ ...preset, status })).toBeUndefined();
  }
  expect(presetServer({ ...preset, url: undefined })).toBeUndefined();
  expect(presetServer({ ...preset, url: 'http://external.example.org' })).toBeUndefined();
});

test('connection previews display literal arguments and refuse hidden or sensitive targets', () => {
  const server = { transport: 'stdio' as const, command: '/opt/docs', args: ['--project', 'a b'] };
  expect(serverPreview(server)).toBe('["/opt/docs","--project","a b"]');
  expect(serverPreview({ ...server, args: ['--token', 'REDACTED'] })).toBeUndefined();
  expect(serverPreview({ ...server, args: undefined })).toBeUndefined();
  expect(serverPreview({ ...server, command: 'docs' })).toBeUndefined();
  expect(serverPreview({ transport: 'http', url: 'https://docs.example.org' })).toBe('https://docs.example.org');
  expect(serverPreview({ transport: 'http', url: 'https://user@docs.example.org' })).toBeUndefined();
  expect(serverPreview({ transport: 'http' })).toBeUndefined();
});

test('registration respects the engine limits before previewing long payloads', () => {
  const local = { ...draft, transport: 'stdio' as const, target: '/opt/docs' };
  expect(parseServer({ ...local, args: JSON.stringify(Array(65).fill('x')) }).ok).toBe(false);
  expect(parseServer({ ...local, args: JSON.stringify(['x'.repeat(2049)]) }).ok).toBe(false);
  expect(parseServer({ ...draft, target: draft.target + 'x'.repeat(2048) }).ok).toBe(false);
  expect(parseTools(Array.from({ length: 257 }, (_, i) => 't' + i).join(',')).ok).toBe(false);
});

test('all ticked is saved as "all of them", and none ticked is never saved as that', () => {
  const offered = ['look', 'build'];
  expect(toolChoice(offered, new Set(offered))).toEqual([]);
  expect(toolChoice(offered, new Set(['build', 'gone']))).toEqual(['build']);
  expect(toolChoice(offered, new Set())).toBeUndefined();
});
