import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { SandboxStatus } from '../data/sandbox';
import type { SandboxState } from '../viewmodels/useSandbox';
import { SafetySection } from './SafetySection';
import { SandboxPanel } from './SandboxPanel';

const status: SandboxStatus = {
  enabled: true,
  vm: true,
  local: { tier: 'native', why: 'Native fallback selected.' },
  chat_platform: { tier: null, why: 'Chat commands require the VM.' },
  native: { ready: true, hint: null },
  vm_tier: { ready: false, why: 'Missing guest image' },
  limits: 'Limits for this OS',
  network_ceiling: 'Proxy limitations for this OS',
  allow_domains: ['.example.org'],
  blocked: [{ host: 'denied.example.org', port: 443, at_ms: 1_700_000_000_000 }],
  labels: null,
};

function html(patch: Partial<SandboxState> = {}) {
  const vm: SandboxState = {
    status, busy: false, domain: '', setDomain: () => {}, run: () => {},
    confirm: () => {}, cancel: () => {}, ...patch,
  };
  return renderToStaticMarkup(<SandboxPanel vm={vm} />);
}

test('Safety loads the sandbox from the engine independently of the auto-approval setting', () => {
  const page = renderToStaticMarkup(<SafetySection />);
  expect(page).not.toContain('Not configurable here');
  expect(page).toContain('aria-label="Sandbox"');
  expect(page).not.toContain('role="switch"');
});

test('local preference and effective tier stay distinct, and chat refusal is read-only', () => {
  const page = html();
  for (const line of [status.local.why, status.chat_platform.why, status.vm_tier.why,
    status.limits, status.network_ceiling, 'Commands blocked', 'Native sandbox']) {
    expect(page).toContain(line);
  }
  expect(page.match(/role="switch"/g)).toHaveLength(2);
  expect(page.match(/checked=""/g)).toHaveLength(2);
  expect(page).not.toContain('Remove labels');
});

test('only reported Windows labels are removable and the confirmation names the risk', () => {
  const active = { ...status, labels: true };
  expect(html({ status: active })).toContain('Remove labels');
  expect(html({ status: { ...status, labels: false } })).not.toContain('Remove labels');
  const confirm = html({ status: active, pending: 'unlabel' });
  expect(confirm).toContain('role="alertdialog"');
  expect(confirm).toContain('restore the labels');
  expect(confirm).toContain('Cancel');
});

test('turning off isolation requires confirmation and host mode disables the VM preference', () => {
  const confirm = html({ pending: 'disable' });
  expect(confirm).toContain('role="alertdialog"');
  expect(confirm).toContain('with your permissions');
  const page = html({ status: { ...status, enabled: false, local: { tier: 'host', why: 'Disabled locally.' } } });
  expect(page).toContain('Unsandboxed host');
  expect(page).toMatch(/role="switch" aria-label="Prefer a virtual machine \(VM\)"[^>]*disabled/);
});

test('allowlist controls name the exact domain and blocked destinations render as text', () => {
  const page = html({ status: { ...status, blocked: [
    ...status.blocked, { host: '<script>', port: 80, at_ms: 0 }, { host: '2001:db8::1', port: 443, at_ms: 1 },
  ] } });
  expect(page).toContain('aria-label="Remove .example.org from allowed domains"');
  expect(page).toContain('aria-label="Domain to allow"');
  expect(page).toContain('denied.example.org:443');
  expect(page).toContain('[2001:db8::1]:443');
  expect(page).toContain('&lt;script&gt;:80');
  expect(page).toContain(new Date(1_700_000_000_000).toLocaleString());
});

test('a rejected domain remains editable and an unreadable status shows a retry without switches', () => {
  const form = html({ domain: 'bad/path', domainError: 'Use a domain name' });
  expect(form).toContain('bad/path');
  expect(form).toContain('Use a domain name');
  const page = html({ status: undefined, error: 'Engine unavailable' });
  expect(page).toContain('Engine unavailable');
  expect(page).toContain('Refresh');
  expect(page).not.toContain('role="switch"');
});

test('the current proxy can have no rules and no recorded blocks', () => {
  const page = html({ status: { ...status, allow_domains: [], blocked: [] } });
  expect(page).toContain('no allowed domains');
  expect(page).toContain('No blocked requests recorded.');
});

test('Safety offers only verified setup or removal according to the profile', () => {
  const files = [
    { name: 'kernel', bytes: 12, sha256: 'a'.repeat(64) },
    { name: 'initrd.img', bytes: 34, sha256: 'b'.repeat(64) },
  ];
  const before = html({status: {...status, vm_setup: {files, installed: false}}});
  expect(before).toContain('Set up VM');
  expect(before).toContain('initrd.img');
  expect(before).toContain('512 MiB');
  expect(before).toContain('.vhdx');
  expect(before).toContain('session ends');
  expect(before).toContain(files[0]!.sha256);
  expect(before).not.toContain('Remove VM');
  const after = html({status: {...status, vm_setup: {files, installed: true}}});
  expect(after).toContain('Remove VM');
  expect(after).not.toContain('Set up VM');
});

test('a project that builds outside is named and can be taken back; elsewhere than on Windows nothing is said', () => {
  expect(html()).not.toContain('build outside the sandbox');
  expect(html({ status: { ...status, labels: false } })).toContain('Regent asks the first time');
  const page = html({ status: { ...status, builds_outside: ['D:\\shop'] } });
  expect(page).toContain('aria-label="Remove: D:\\shop"');
});
