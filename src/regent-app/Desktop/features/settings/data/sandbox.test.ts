import { expect, test } from 'bun:test';
import { err, failure, ok } from '@/shared/kernel/result';
import { requestSandbox } from './sandbox';

test('requesting status never assumes a missing or malformed tier is safe', async () => {
  const result = await requestSandbox({ type: 'status' }, async (method, params) => {
    expect([method, params]).toEqual(['sandbox.status', {}]);
    return ok({ enabled: true, local: { tier: 'native' } });
  });
  expect(result.ok).toBe(false);
});

test('only local sessions can change tier or turn off isolation, with engine errors preserved', async () => {
  const calls: unknown[] = [];
  const rejected = err(failure('rpc', 'Owner permission required'));
  const call = async (method: string, params: Record<string, unknown>) => {
    calls.push([method, params]);
    return rejected;
  };
  expect(await requestSandbox({ type: 'enabled', value: false }, call)).toEqual(rejected);
  await requestSandbox({ type: 'vm', value: true }, call);
  await requestSandbox({ type: 'allow', domain: ' .example.org ' }, call);
  await requestSandbox({ type: 'deny', domain: 'example.org' }, call);
  await requestSandbox({ type: 'unlabel' }, call);
  await requestSandbox({ type: 'builds_off', folder: 'D:\\shop' }, call);
  expect(calls).toEqual([
    ['sandbox.set', { kind: 'local', enabled: false }],
    ['sandbox.set', { kind: 'local', vm: true }],
    ['sandbox.allow', { domain: '.example.org' }],
    ['sandbox.deny', { domain: 'example.org' }],
    ['sandbox.unlabel', {}],
    ['sandbox.builds_off', { folder: 'D:\\shop' }],
  ]);
});

test('VM management uses owner-only bridge method names and the displayed pins', async () => {
  const files = [
    { name: 'kernel', bytes: 12, sha256: 'a'.repeat(64) },
    { name: 'initrd.img', bytes: 34, sha256: 'b'.repeat(64) },
  ];
  const calls: unknown[] = [];
  const call = async (method: string, params: Record<string, unknown>) => {
    calls.push([method, params]);
    return err(failure('rpc', 'Owner permission required'));
  };
  await requestSandbox({ type: 'vm_setup', source: 'folder', files }, call);
  await requestSandbox({ type: 'vm_remove' }, call);
  expect(calls).toEqual([
    ['sandbox.vm_setup', { source: 'folder', files, confirm: true }],
    ['sandbox.vm_remove', { confirm: true }],
  ]);
});
