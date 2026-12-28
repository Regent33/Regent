// Physics, chemistry, life and the earth: what a model writes for each.
import { branch, flag, list, maybe, number, oneOf, or, shape, text } from '../read';

const side = shape({ name: text(24), weight: number(0, 1e6), distance: number(0.01, 1e6) });

export const PHYSICS = {
  forces: shape({ forces: list(shape({ name: text(24), angle: number(-360, 360), size: number(0, 1e9) }), 8), body: or(text(24), ''), slope: or(number(0, 60), 0), unit: or(text(6), 'N') }),
  wave: shape({ waves: list(shape({ height: or(number(0.05, 1e6), 1), length: or(number(0.05, 1e6), 1), name: or(text(24), '') }, { height: ['amplitude'], length: ['wavelength'] }), 3), sum: or(flag, false), unit: or(text(8), '') }),
  circuit: shape({ parts: list(shape({ kind: oneOf('lamp', 'resistor', 'switch', 'motor', 'meter', 'capacitor'), label: or(text(20), '') }, { label: ['name', 'value'] }), 5), battery: or(text(16), '9 V'), parallel: or(flag, false) }),
  lens: shape({ focal: number(0.1, 1e4), distance: number(0.1, 1e4), kind: or(oneOf('collecting', 'converging', 'diverging', 'spreading'), 'collecting'), unit: or(text(6), 'cm') }, { focal: ['f'], distance: ['object'] }),
  refraction: shape({ angle: number(0, 89), from: or(shape({ name: text(20), n: number(1, 4) }), { name: 'Air', n: 1 }), to: or(shape({ name: text(20), n: number(1, 4) }), { name: 'Water', n: 1.33 }) }),
  pendulum: shape({ length: number(0.01, 1000), angle: or(number(1, 80), 24), gravity: or(number(0.1, 300), 9.81) }),
  throw: shape({ speed: number(0.1, 1e4), angle: or(number(0, 90), 45), height: or(number(0, 1e4), 0), gravity: or(number(0.1, 300), 9.81) }),
  spring: shape({ mass: number(0.001, 1e5), stiffness: number(0.001, 1e7) }, { stiffness: ['k'] }),
  field: shape({ charges: list(shape({ charge: number(-3, 3), x: number(-10, 10), y: number(-10, 10) }, { charge: ['sign', 'q'] }), 4) }),
  lever: shape({ left: side, right: side, unit: or(text(6), 'kg') }),
  spectrum: shape({ marks: or(list(shape({ name: text(30), nm: number(1e-5, 1e15) }, { nm: ['wavelength'] }), 5), []) }),
};
export const CHEMISTRY = {
  atom: shape({ element: text(16), neutrons: maybe(number(0, 90)) }, { element: ['symbol', 'protons'] }),
  orbitals: shape({ element: text(16) }, { element: ['symbol', 'protons'] }),
  periodic: shape({ elements: list(text(16), 40) }, { elements: ['highlight', 'mark'] }),
  reaction: shape({ left: list(shape({ formula: text(16), count: or(number(1, 20), 1) }), 4), right: list(shape({ formula: text(16), count: or(number(1, 20), 1) }), 4), over: or(text(24), ''), both: or(flag, false) }, { left: ['from', 'reactants'], right: ['to', 'products'], over: ['conditions'] }),
  ph: shape({ marks: list(shape({ name: text(24), ph: number(0, 14) }, { ph: ['value'] }), 8) }),
  energy: shape({ start: number(), peak: number(), end: number(), names: or(list(text(24), 3), []), unit: or(text(8), 'kJ/mol') }),
  particles: shape({ states: or(list(oneOf('solid', 'liquid', 'gas'), 3), ['solid', 'liquid', 'gas'] as ('solid' | 'liquid' | 'gas')[]), names: or(list(text(24), 3), []) }),
};
export const EARTH = {
  population: shape({ ages: list(text(10), 14, 3), left: shape({ name: text(20), values: list(number(0), 14, 3) }), right: shape({ name: text(20), values: list(number(0), 14, 3) }), unit: or(text(12), '%') }),
  cladogram: shape({ root: branch(6, 30) }, { root: ['tree'] }),
  moon: shape({ mark: or(text(24), '') }, { mark: ['phase'] }),
  pulse: shape({ rate: or(number(20, 240), 70) }, { rate: ['bpm'] }),
};
