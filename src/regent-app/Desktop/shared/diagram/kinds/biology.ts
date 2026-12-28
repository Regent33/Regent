// Living things: what a model writes for each. The pictures bring their own
// names; `mark` says which part is lit.
import { flag, list, maybe, NO, number, oneOf, or, type Reader, shape, text, when } from '../read';

/** A picture of something that always looks alike. */
const picture = { mark: or(text(40), ''), labels: or(flag, true) };
/** Asked for as a "plant cell" or a "frog", the name itself says which. */
const BY_NAME = { kind: ['type'] };
const ALIKE = { mark: ['highlight', 'part', 'focus'], ...BY_NAME };
const drawn = <F extends Record<string, Reader<unknown>>>(more: F) => shape({ ...picture, ...more }, ALIKE as object);

/** Someone, whom they had children with, and those children. */
export interface Relative { name: string; sex: 'f' | 'm'; sick: boolean; carrier: boolean; partner?: Relative; children: Relative[] }
type Raw = Record<string, unknown>;
const yes = (v: unknown) => v === true || v === 1 || v === 'true' || v === 'yes';

const family = (deep: number, most: number): Reader<Relative> => (v) => {
  let left = most;
  const read = (x: unknown, level: number): Relative | undefined => {
    if (x === null || typeof x !== 'object' || left <= 0) return undefined;
    left -= 1;
    const o = x as Raw;
    const name = text(24)(o.name ?? o.label);
    const kids = level >= deep || !Array.isArray(o.children) ? [] : o.children.slice(0, 7);
    const partner = level > deep ? undefined : read(o.partner ?? o.spouse, deep + 1);
    return {
      name: name === NO ? '' : name,
      sex: typeof o.sex === 'string' && /^(m|boy)/i.test(o.sex.trim()) ? 'm' : 'f',
      sick: yes(o.sick ?? o.affected ?? o.has), carrier: yes(o.carrier ?? o.carries),
      ...(partner === undefined ? {} : { partner }),
      children: kids.map((k) => read(k, level + 1)).filter((k): k is Relative => k !== undefined),
    };
  };
  return read(v, 1) ?? NO;
};

const water = shape({ name: text(24), amount: number(0, 100) }, { amount: ['percent', 'value'] });
const tonnes = number(0, 1e5);
const crowd = shape({ name: text(16), start: number(0.1, 1e9) }, { start: ['value', 'count'] });
/** 0.6 and 60 both mean 60 %. */
const share: Reader<number> = (v) => { const n = number(0, 100)(v); return typeof n === 'number' ? Math.min(0.95, n > 1 ? n / 100 : n) : n; };
/** The letters of DNA or RNA and nothing else; spaces and ends like 5' are left out. */
const letters = (least: number, most: number): Reader<string> => (v) => {
  const s = (typeof v === 'string' ? v : '').toUpperCase().replace(/[\s\d'\-]/g, '');
  return /^[ACGTU]+$/.test(s) && s.length >= least ? s.slice(0, most) : NO;
};
/** AaBb: two genes, two letters each. */
const pairs = when(text(4), (s) => /^[A-Za-z]{4}$/.test(s) && s[0].toLowerCase() === s[1].toLowerCase() && s[2].toLowerCase() === s[3].toLowerCase() && s[0].toLowerCase() !== s[2].toLowerCase());
const sexes: Reader<string> = (v) => {
  const s = (typeof v === 'string' ? v : '').toUpperCase().trim();
  return s.startsWith('M') ? 'XY' : s.startsWith('F') || s.startsWith('W') ? 'XX' : /^X{1,3}Y{0,2}$/.test(s) ? s : NO;
};

export const BIOLOGY = {
  livingcell: drawn({ kind: oneOf('animal', 'plant') }),
  bacterium: drawn({}),
  virus: drawn({ kind: oneOf('enveloped', 'phage', 'bacteriophage') }),
  mitochondrion: drawn({}),
  chloroplast: drawn({}),
  membrane: drawn({}),
  mitosis: drawn({}),
  meiosis: drawn({}),
  osmosis: shape({ left: or(water, { name: 'Pure water', amount: 0 }), right: or(water, { name: 'Sugar water', amount: 10 }), what: or(text(16), 'sugar') }),
  replication: shape({ dna: or(letters(4, 14), 'ATGCGTAC') }, { dna: ['sequence', 'strand'] }),
  translation: shape({ sequence: letters(6, 60) }, { sequence: ['dna', 'rna', 'mrna'] }),
  mutation: shape({ before: letters(3, 27), after: letters(3, 27), names: or(list(text(30), 2), []), effect: or(text(60), '') }, { before: ['from', 'normal'], after: ['to', 'mutated'] }),
  pedigree: shape({ family: family(4, 26), trait: or(text(24), '') }, { family: ['root', 'person'] }),
  dihybrid: shape({ parents: list(pairs, 2, 2), traits: list(shape({ dominant: text(20), recessive: text(20) }), 2, 2) }),
  karyotype: shape({ sex: or(sexes, 'XX'), extra: or(number(0, 22), 0) }, { extra: ['trisomy'] }),
  operon: shape({ labels: or(flag, true) }),
  crispr: shape({ dna: or(letters(23, 34), ''), gene: or(text(24), '') }, { dna: ['sequence', 'target'] }),
  pcr: shape({ cycles: or(number(1, 40), 30), start: or(number(1, 1e6), 1) }),
  heart: drawn({}),
  circulation: shape({ rate: or(number(20, 240), 70), stroke: or(number(20, 200), 70), labels: or(flag, true) }, { rate: ['bpm'] }),
  lungs: drawn({}),
  digestion: drawn({}),
  nephron: drawn({}),
  nerve: drawn({}),
  synapse: drawn({ transmitter: or(text(20), 'Transmitter') }),
  actionpotential: shape({ rest: or(number(-100, -40), -70), threshold: or(number(-90, -30), -55), peak: or(number(0, 60), 30) }),
  reflex: shape({ labels: or(flag, true) }),
  brain: drawn({}),
  eye: drawn({ sight: oneOf('normal', 'short', 'long') }),
  ear: drawn({}),
  skin: drawn({}),
  muscle: drawn({}),
  antibody: drawn({ germ: or(text(24), 'Germ') }),
  homeostasis: shape({
    what: or(text(20), 'Blood sugar'), normal: or(text(24), 'about 90 mg/dl'),
    high: or(list(text(50), 3, 2), ['Sugar goes up after a meal', 'Pancreas sends insulin', 'Cells and liver take sugar in']),
    low: or(list(text(50), 3, 2), ['Sugar goes down between meals', 'Pancreas sends glucagon', 'Liver lets sugar out']),
  }),
  photosynthesis: drawn({}),
  leaf: drawn({}),
  flower: drawn({}),
  germination: shape({ days: or(list(text(12), 5), []), labels: or(flag, true) }),
  sap: shape({ labels: or(flag, true) }),
  foodweb: shape({ eats: list(when(shape({ eater: text(24), food: text(24) }, { eater: ['who', 'predator'], food: ['what', 'prey'] }), (e) => e.eater !== e.food), 30), without: or(text(24), '') }, { eats: ['links'], without: ['remove'] }),
  trophic: shape({ levels: list(text(30), 5, 2), energy: or(number(1, 1e9), 10000), unit: or(text(16), 'kJ'), percent: or(number(1, 50), 10) }),
  carboncycle: shape({ plants: or(tonnes, 140), breath: or(tonnes, 137), burning: or(tonnes, 10), seaIn: or(tonnes, 80), seaOut: or(tonnes, 78), air: or(tonnes, 870) }, { breath: ['breathing', 'respiration'], burning: ['fossil'] }),
  nitrogencycle: shape({ labels: or(flag, true) }),
  metamorphosis: shape({ kind: oneOf('butterfly', 'frog'), labels: or(flag, true) }, BY_NAME),
  predatorprey: shape({
    prey: or(crowd, { name: 'Hares', start: 40 }), hunter: or(crowd, { name: 'Lynxes', start: 9 }), time: or(text(16), 'years'),
    birth: or(number(0.01, 10), 0.8), eaten: maybe(number(1e-6, 10)), gain: maybe(number(1e-6, 10)), death: or(number(0.01, 10), 0.6),
  }, { hunter: ['predator', 'hunters'] }),
  logistic: shape({ limit: number(2, 1e12), start: or(number(1, 1e12), 10), rate: or(number(0.001, 10), 0.5), name: or(text(24), 'how many'), time: or(text(16), 'hours') }, { limit: ['capacity'] }),
  epidemic: shape({ r: number(0.1, 20), days: or(number(1, 60), 7), immune: or(share, 0) }, { r: ['r0'], immune: ['vaccinated'] }),
  selection: shape({ trait: or(text(16), 'dark'), share: or(number(1, 99), 10), better: or(number(1, 10), 1.6), rounds: or(number(3, 60), 9), why: or(text(70), '') }, { better: ['advantage', 'fitness'], rounds: ['generations'] }),
  enzyme: shape({ enzyme: text(16), substrate: text(24), products: list(text(24), 2) }, { enzyme: ['name'] }),
};
