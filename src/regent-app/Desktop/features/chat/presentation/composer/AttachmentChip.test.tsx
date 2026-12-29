import { afterEach, beforeEach, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { rememberLocalPreview } from '@/shared/state/localPreviews';
import { installFakeDecoder, png, tiff } from '@/shared/state/localPreviews.testkit';
import { AttachmentChip } from './AttachmentChip';

let kit: ReturnType<typeof installFakeDecoder>;
beforeEach(() => {
  kit = installFakeDecoder();
});
afterEach(() => kit.restore());

const ID = '0b7c6f3e-1d2a-4c5b-9e8f-7a6b5c4d3e2f-';
const remove = (name: string) => `Remove ${name}`;
const chip = (file: File) =>
  renderToStaticMarkup(<AttachmentChip file={file} removeLabel={remove} onRemove={() => {}} />);

test('a TIFF is a name chip with a plain "No preview" note', async () => {
  const file = new File([tiff({ little: true, width: 10, height: 10 })], `${ID}scan.tiff`, { type: 'image/tiff' });
  await rememberLocalPreview(file.name, file);
  const html = chip(file);
  expect(html).toContain('scan.tiff');
  expect(html).toContain('No preview');
  expect(html).not.toContain('<img');
  expect(html).not.toContain(ID); // the person's name, without the staging id
});

test('a picture that decodes shows itself, with no note', async () => {
  const file = png(`${ID}shot.png`);
  await rememberLocalPreview(file.name, file);
  const html = chip(file);
  expect(html).toContain('<img');
  expect(html).not.toContain('No preview');
});

test('a document is a plain name chip with no note', () => {
  const html = chip(new File(['%PDF'], `${ID}report.pdf`, { type: 'application/pdf' }));
  expect(html).toContain('report.pdf');
  expect(html).not.toContain('No preview');
});

test('the remove button names its file and has a 24 px hit area', async () => {
  const html = chip(new File(['x'], `${ID}notes.txt`));
  expect(html).toContain('aria-label="Remove notes.txt"');
  expect(html).toContain('size-6');
});
