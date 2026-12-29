import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { EffortCard } from './EffortCard';
import { EffortPill } from './EffortPill';
import { EffortSlider } from './EffortSlider';
import { goldAt } from './drawBeam';
import { silverAt } from './drawStrands';
import { LINE, levelAt, placeOf, powerOf } from './levels';

const slider = (value: 'default' | 'high' | 'xhigh' | 'ultra', drag: number | null = null) =>
  renderToStaticMarkup(<EffortSlider value={value} drag={drag} onDrag={() => {}} onPick={() => {}} />);

test('every level but Default has its own place on the slider, and the nearest one wins', () => {
  expect(LINE.map((level) => levelAt(placeOf(level)))).toEqual(['low', 'medium', 'high', 'xhigh', 'max', 'ultra']);
  expect([0.09, 0.11, 0.31, 0.49, 0.51, 0.71, 0.91].map(levelAt)).toEqual(['low', 'medium', 'high', 'high', 'xhigh', 'max', 'ultra']);
  expect([-4, 9].map(levelAt)).toEqual(['low', 'ultra']);
});

test('Max does not look like XHigh: gold runs along the beam between them', () => {
  expect(goldAt(powerOf('xhigh'))).toBe(0);
  expect(goldAt((powerOf('xhigh') + powerOf('max')) / 2)).toBeCloseTo(0.53, 1);
  expect(goldAt(powerOf('max'))).toBe(1);
});

test('Ultra does not look like Max: silver runs along the beam between them', () => {
  expect(silverAt(placeOf('max'))).toBe(0);
  expect(silverAt((placeOf('max') + placeOf('ultra')) / 2)).toBeCloseTo(0.53, 1);
  expect(silverAt(placeOf('ultra'))).toBe(1);
});

test('the levels up to Max keep the power their pictures were drawn for', () => {
  expect((['low', 'medium', 'high', 'xhigh', 'max'] as const).map((level) => powerOf(level).toFixed(6))).toEqual([0, 0.25, 0.5, 0.75, 1].map((n) => n.toFixed(6)));
});

test('the slider is a real range that says the level, not a number', () => {
  const html = slider('ultra');
  expect(html).toContain('type="range"');
  expect(html).toContain('max="6"');
  expect(html).toContain('aria-valuetext="Ultra"');
  expect(html).toContain('aria-label="Reasoning effort"');
});

test('while it is held, it says the level it would land on', () => {
  expect(slider('high', 0.05)).toContain('aria-valuetext="Low"');
});

test('Default is its own button above the slider, lit when it is the one', () => {
  const html = renderToStaticMarkup(<EffortCard />);
  expect(html).toContain('The model decides how long to think.');
  expect(html).toMatch(/aria-pressed="true"[^>]*>Default</);
  expect(slider('default')).toContain('aria-valuetext="Default"');
  expect(slider('default')).not.toContain('data-on');
});

test('the small pill opens a dialog and says the level to a screen reader', () => {
  const html = renderToStaticMarkup(<EffortPill compact />);
  expect(html).toContain('aria-haspopup="dialog"');
  expect(html).toContain('aria-label="Reasoning effort: Default"');
});

test('Thinking is a switch in the same card, on until someone turns it off', () => {
  const html = renderToStaticMarkup(<EffortCard />);
  expect(html).toMatch(/<input[^>]*role="switch"[^>]*aria-label="Thinking"[^>]*checked=""/);
  expect(html).toContain('The model thinks before it answers.');
});

// Owner, 2026-12-26: "Effort pop up is too crowded".
test('what is under the slider starts folded, behind one line', () => {
  const html = renderToStaticMarkup(<EffortCard />);
  expect(html).toMatch(/<details(?![^>]* open)/);
  expect(html).toContain('>More<');
});
