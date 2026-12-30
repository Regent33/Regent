import { expect, test } from 'bun:test';
import type { ReactElement } from 'react';
import { SentFiles } from '@/shared/ui/UserMessage';
import type { TranscriptItem } from '@/shared/kernel/transcript';

const NAME = '0b7c6f3e-1d2a-4c5b-9e8f-7a6b5c4d3e2f-shot.png';

type Sent = Extract<TranscriptItem, { kind: 'user' }>;

/** React's identity for each picture chip of a message. */
function chipIdentities(item: Sent): (string | null)[] {
  const list = SentFiles({ item }) as ReactElement<{ children: ReactElement[] }>;
  return list.props.children.map((chip) => chip.key);
}

// Staging swaps the chip's name for its staged path. If its identity followed
// that, React would remount the picture: a flash, and a lightbox the user had
// open on the just-sent image would close.
test('a picture chip keeps its identity when staging swaps its name for the path', () => {
  const sending: Sent = { kind: 'user', text: '', attachments: [NAME], staging: true };
  const staged: Sent = { kind: 'user', text: '', attachments: [`/h/attachments/s1/${NAME}`] };
  expect(chipIdentities(sending)).toHaveLength(1);
  expect(chipIdentities(staged)).toEqual(chipIdentities(sending));
});
