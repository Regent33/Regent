import { expect, test } from 'bun:test';
import { placeFor } from './popPlace';

test('a pop-up opens where it is asked to while it fits', () => {
  expect(placeFor('up', 300, 420, 900)).toEqual({ side: 'up', room: 420 });
  expect(placeFor('down', 300, 900, 300)).toEqual({ side: 'down', room: 300 });
});

test('it turns round where it would be cut off', () => {
  // Create: the message box stands high on the page.
  expect(placeFor('up', 300, 210, 480)).toEqual({ side: 'down', room: 480 });
  expect(placeFor('down', 300, 480, 210)).toEqual({ side: 'up', room: 480 });
});

test('with too little room on both sides it takes the bigger one and scrolls', () => {
  expect(placeFor('up', 500, 310, 260)).toEqual({ side: 'up', room: 310 });
});
