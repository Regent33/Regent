// Ideas, plans and stories, and more in space: what a model writes for each.
import { flag, list, number, oneOf, or, shape, text } from '../read';

const card = shape({ label: text(60), detail: or(text(90), '') }, { detail: ['description'] });
const spot = (v: unknown) => shape({ x: number(-1e4, 1e4), y: number(-1e4, 1e4), z: number(-1e4, 1e4) })(Array.isArray(v) ? { x: v[0], y: v[1], z: v[2] } : v);

export const IDEAS = {
  swimlane: shape({ lanes: list(text(24), 6, 2), steps: list(shape({ label: text(48), lane: text(24) }), 14, 2) }),
  fishbone: shape({ effect: text(48), causes: list(shape({ label: text(28), items: or(list(text(32), 4), []) }, { items: ['children', 'points'] }), 8, 2) }, { effect: ['problem'] }),
  board: shape({ columns: list(shape({ name: text(24), cards: list(text(56), 7, 0) }, { cards: ['items'] }), 5, 2) }),
  swot: shape({ strengths: list(text(48), 5), weaknesses: list(text(48), 5), opportunities: list(text(48), 5), threats: list(text(48), 5) }),
  stairs: shape({ steps: list(card, 7, 2) }),
  onion: shape({ rings: list(card, 6, 2) }, { rings: ['layers'] }),
  gears: shape({ gears: list(shape({ label: text(28), teeth: or(number(8, 40), 16) }), 5, 2) }),
  bridge: shape({ from: text(40), to: text(40), pillars: list(text(28), 6) }, { pillars: ['steps'] }),
  story: shape({ points: list(shape({ label: text(40), height: number(0, 10) }, { height: ['tension', 'value'] }), 10, 3) }),
  checklist: shape({ items: list(shape({ label: text(60), done: or(flag, false) }), 10) }, { items: ['steps', 'tasks'] }),
};
export const SPACES = {
  lattice: shape({ kind: oneOf('salt', 'cubic', 'body', 'face', 'diamond'), names: or(list(text(16), 2), []) }),
  cutaway: shape({ layers: list(shape({ label: text(28), radius: number(0) }, { radius: ['r', 'size'] }), 7, 2) }),
  vectors3d: shape({ vectors: list(spot, 5), names: or(list(text(12), 5), []), sum: or(flag, false) }),
  network3d: shape({ nodes: list(text(24), 24, 2), links: list(shape({ from: text(24), to: text(24) }), 48) }, { links: ['edges'] }),
};
