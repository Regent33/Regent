import { expect, test } from 'bun:test';
import { edgeFor, placeFor } from './popPlace';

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

test('it lines up with the other edge where it would be cut off', () => {
  expect(edgeFor('left', 248, 170, 540)).toBe('right');
  expect(edgeFor('right', 248, 540, 120)).toBe('left');
  expect(edgeFor('left', 248, 300, 540)).toBe('left');
  // Cut off either way: where it was asked to be.
  expect(edgeFor('right', 600, 540, 120)).toBe('right');
});
