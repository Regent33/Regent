import { expect, test } from 'bun:test';
import { attachFullScreen } from './useFullScreen';

function rig() {
  const player = {} as HTMLElement;
  const card = { contains: (el: unknown) => el === card || el === player } as unknown as HTMLElement;
  const doc = Object.assign(new EventTarget(), { fullscreenElement: null as Element | null });
  const log: string[] = [];
  const stop = attachFullScreen(
    doc as never,
    () => card,
    (on) => log.push(`card ${on}`),
    (on) => log.push(`screen ${on}`),
  );
  const show = (el: Element | null) => {
    doc.fullscreenElement = el;
    doc.dispatchEvent(new Event('fullscreenchange'));
  };
  return { card, player, log, stop, show };
}

test('the card fills the screen, and leaving it gives the window back', () => {
  const r = rig();
  r.show(r.card);
  expect(r.log).toEqual(['card true', 'screen true']);
  r.show(null);
  expect(r.log.slice(2)).toEqual(['card false', 'screen false']);
});

test("a player's own full-screen button fills the screen too, without the card's bar", () => {
  const r = rig();
  r.show(r.player);
  expect(r.log).toEqual(['card false', 'screen true']);
});

test('something else going full screen is not ours', () => {
  const r = rig();
  r.show({} as Element);
  expect(r.log).toEqual(['card false']);
});

test('a card closed while full never leaves the window stuck there', () => {
  const r = rig();
  r.show(r.card);
  r.stop();
  expect(r.log.at(-1)).toBe('screen false');
  r.show(null);
  expect(r.log).toHaveLength(3);
});
