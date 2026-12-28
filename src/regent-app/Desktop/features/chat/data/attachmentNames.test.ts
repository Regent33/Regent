import { expect, test } from 'bun:test';
import { ATTACHMENT_ID, attachmentLabel } from '@/shared/kernel/attachmentName';
import { withAttachmentIds } from './attachmentNames';

const file = (name: string, body = 'bytes') => new File([body], name, { type: 'image/png' });

test('two image.png drops get distinct staged names and both still read image.png', () => {
  const [a, b] = withAttachmentIds([file('image.png'), file('image.png')]);
  expect(a?.name).not.toBe(b?.name);
  expect(ATTACHMENT_ID.test(a?.name ?? '')).toBe(true);
  expect(attachmentLabel(a?.name ?? '')).toBe('image.png');
  expect(attachmentLabel(b?.name ?? '')).toBe('image.png');
});

test('the same name dropped in a LATER message is still a different file', () => {
  // Each message's draft starts empty; uniqueness can't depend on the draft.
  const [first] = withAttachmentIds([file('image.png')]);
  const [second] = withAttachmentIds([file('image.png')]);
  expect(first?.name).not.toBe(second?.name);
});

test('a paste keeps the id it already has', () => {
  const pasted = file('pasted-0b7c6f3e-1d2a-4c5b-9e8f-7a6b5c4d3e2f-image.png');
  expect(withAttachmentIds([pasted])[0]).toBe(pasted);
  expect(attachmentLabel(pasted.name)).toBe('image.png');
});

test('a renamed file keeps its bytes and type', async () => {
  const [renamed] = withAttachmentIds([file('a.png', 'second')]);
  expect(renamed?.type).toBe('image/png');
  expect(await renamed?.text()).toBe('second');
});

test('a staged path labels as its plain name; a name without an id is left alone', () => {
  const path = 'C:\\Users\\me\\.regent\\attachments\\s1\\0b7c6f3e-1d2a-4c5b-9e8f-7a6b5c4d3e2f-report.pdf';
  expect(attachmentLabel(path)).toBe('report.pdf');
  expect(attachmentLabel('/home/me/.regent/attachments/s1/chart.png')).toBe('chart.png');
});
