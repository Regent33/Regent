import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { ReportState } from '@/features/settings/viewmodels/useReport';
import { ReportPanel } from './ReportPanel';

const html = (patch: Partial<ReportState> = {}) =>
  renderToStaticMarkup(<ReportPanel report={{ saving: false, save: () => {}, show: () => {}, ...patch }} />);

test('what goes in and what stays out is on the page before anything is saved', () => {
  const out = html();
  expect(out).toContain('Regent sends nothing');
  expect(out).toContain('with secret values hidden');
  expect(out).toContain('Your keys');
  expect(out).toContain('Your chats and memory');
  expect(out).toContain('Read the file before you share it');
  expect(out).toContain('Save report');
  expect(out).not.toContain('Show in folder');
});

test('a saved report says where it is and can be shown again', () => {
  const out = html({ path: 'D:\\regent\\debug\\regent-report-1.txt' });
  expect(out).toContain('role="status"');
  expect(out).toContain('regent-report-1.txt');
  expect(out).toContain('Show in folder');
});

test('while saving the button cannot be pressed twice, and a failure is said', () => {
  expect(html({ saving: true })).toContain('disabled=""');
  const failed = html({ error: 'the disk is full' });
  expect(failed).toContain('role="alert"');
  expect(failed).toContain('the disk is full');
});
