// The 118 elements: their signs, names, places in the table and electrons.
const LIST = `H Hydrogen,He Helium,Li Lithium,Be Beryllium,B Boron,C Carbon,N Nitrogen,O Oxygen,F Fluorine,Ne Neon,Na Sodium,Mg Magnesium,Al Aluminium,Si Silicon,P Phosphorus,S Sulfur,Cl Chlorine,Ar Argon,K Potassium,Ca Calcium,Sc Scandium,Ti Titanium,V Vanadium,Cr Chromium,Mn Manganese,Fe Iron,Co Cobalt,Ni Nickel,Cu Copper,Zn Zinc,Ga Gallium,Ge Germanium,As Arsenic,Se Selenium,Br Bromine,Kr Krypton,Rb Rubidium,Sr Strontium,Y Yttrium,Zr Zirconium,Nb Niobium,Mo Molybdenum,Tc Technetium,Ru Ruthenium,Rh Rhodium,Pd Palladium,Ag Silver,Cd Cadmium,In Indium,Sn Tin,Sb Antimony,Te Tellurium,I Iodine,Xe Xenon,Cs Caesium,Ba Barium,La Lanthanum,Ce Cerium,Pr Praseodymium,Nd Neodymium,Pm Promethium,Sm Samarium,Eu Europium,Gd Gadolinium,Tb Terbium,Dy Dysprosium,Ho Holmium,Er Erbium,Tm Thulium,Yb Ytterbium,Lu Lutetium,Hf Hafnium,Ta Tantalum,W Tungsten,Re Rhenium,Os Osmium,Ir Iridium,Pt Platinum,Au Gold,Hg Mercury,Tl Thallium,Pb Lead,Bi Bismuth,Po Polonium,At Astatine,Rn Radon,Fr Francium,Ra Radium,Ac Actinium,Th Thorium,Pa Protactinium,U Uranium,Np Neptunium,Pu Plutonium,Am Americium,Cm Curium,Bk Berkelium,Cf Californium,Es Einsteinium,Fm Fermium,Md Mendelevium,No Nobelium,Lr Lawrencium,Rf Rutherfordium,Db Dubnium,Sg Seaborgium,Bh Bohrium,Hs Hassium,Mt Meitnerium,Ds Darmstadtium,Rg Roentgenium,Cn Copernicium,Nh Nihonium,Fl Flerovium,Mc Moscovium,Lv Livermorium,Ts Tennessine,Og Oganesson`;
export interface Element { readonly z: number; readonly sign: string; readonly name: string }
export const ELEMENTS: readonly Element[] = LIST.split(',').map((e, i) => { const [sign, name] = e.split(' '); return { z: i + 1, sign, name }; });
/** By sign, name or number; "Aluminum", "Sulphur" and "Cesium" too. */
export function element(said: string): Element | undefined {
  const s = said.trim();
  const low = s.toLowerCase().replace('aluminum', 'aluminium').replace('sulph', 'sulf').replace('cesium', 'caesium');
  return ELEMENTS.find((e) => e.sign === s) ?? ELEMENTS.find((e) => e.name.toLowerCase() === low || String(e.z) === s) ?? ELEMENTS.find((e) => e.sign.toLowerCase() === low);
}
/** Neutrons of the most common kind of each of the first 54 atoms. */
const NEUTRONS = [0, 2, 4, 5, 6, 6, 7, 8, 10, 10, 12, 12, 14, 14, 16, 16, 18, 22, 20, 20, 24, 26, 28, 28, 30, 30, 32, 30, 34, 34, 38, 42, 42, 46, 44, 48, 48, 50, 50, 50, 52, 56, 55, 58, 58, 60, 60, 66, 66, 70, 70, 78, 74, 78];
export const neutronsOf = (z: number): number => NEUTRONS[z - 1] ?? Math.round(z * (1.2 + z / 280));

const ORDER = ['1s', '2s', '2p', '3s', '3p', '4s', '3d', '4p', '5s', '4d', '5p', '6s', '4f', '5d', '6p', '7s', '5f', '6d', '7p'] as const;
const ROOM: Record<string, number> = { s: 2, p: 6, d: 10, f: 14 };
/** Atoms that take electrons out of an outer s for a d (or f) of their own. */
const MOVED: Record<number, readonly [from: string, to: string, many: number][]> = {
  24: [['4s', '3d', 1]], 29: [['4s', '3d', 1]], 41: [['5s', '4d', 1]], 42: [['5s', '4d', 1]], 44: [['5s', '4d', 1]], 45: [['5s', '4d', 1]], 46: [['5s', '4d', 2]], 47: [['5s', '4d', 1]],
  57: [['4f', '5d', 1]], 58: [['4f', '5d', 1]], 64: [['4f', '5d', 1]], 78: [['6s', '5d', 1]], 79: [['6s', '5d', 1]], 89: [['5f', '6d', 1]], 90: [['5f', '6d', 2]], 91: [['5f', '6d', 1]], 92: [['5f', '6d', 1]], 93: [['5f', '6d', 1]], 96: [['5f', '6d', 1]], 103: [['6d', '7p', 1]],
};
/** Which electrons an atom has, orbital by orbital, in the order they fill. */
export function orbitalsOf(z: number): { name: string; room: number; electrons: number }[] {
  let left = z;
  const all = ORDER.map((name) => { const room = ROOM[name[1]]; const electrons = Math.min(room, left); left -= electrons; return { name, room, electrons }; });
  for (const [from, to, many] of MOVED[z] ?? []) { all.find((o) => o.name === from)!.electrons -= many; all.find((o) => o.name === to)!.electrons += many; }
  return all.filter((o) => o.electrons > 0);
}
/** Electrons per shell, from the inside out. */
export function shellsOf(z: number): number[] {
  const out: number[] = [];
  for (const o of orbitalsOf(z)) { const n = Number(o.name[0]) - 1; out[n] = (out[n] ?? 0) + o.electrons; }
  return out;
}
/** Column 1 to 18 and row 1 to 7 of the table; the two long rows stand below it as 9 and 10. */
export function placeOf(z: number): readonly [column: number, row: number] {
  if (z >= 57 && z <= 71) return [z - 57 + 3, 9];
  if (z >= 89 && z <= 103) return [z - 89 + 3, 10];
  const starts = [1, 3, 11, 19, 37, 55, 87];
  const row = starts.findLastIndex((s) => z >= s);
  const i = z - starts[row];
  if (row === 0) return [i === 0 ? 1 : 18, 1];
  if (row <= 2) return [i < 2 ? i + 1 : i + 11, row + 1];
  if (row <= 4) return [i + 1, row + 1];
  return [i < 2 ? i + 1 : i - 13, row + 1];
}
/** How many of each atom a formula has: "Ca(OH)2" is one Ca, two O and two H. */
export function atomsOf(formula: string): Map<string, number> {
  const parts = formula.replace(/[₀-₉]/g, (c) => String('₀₁₂₃₄₅₆₇₈₉'.indexOf(c))).replace(/\^?[0-9]*[+-]$|\((?:s|l|g|aq)\)$/g, '').match(/[A-Z][a-z]?|\d+|[()[\]·]/g) ?? [];
  const stack = [new Map<string, number>()];
  const add = (to: Map<string, number>, from: ReadonlyMap<string, number>, times: number) => { for (const [k, n] of from) to.set(k, (to.get(k) ?? 0) + n * times); };
  for (let i = 0; i < parts.length; i++) {
    const [p, next] = [parts[i], Number(parts[i + 1])];
    const many = Number.isFinite(next) ? next : 1;
    if (p === '(' || p === '[') stack.push(new Map());
    else if ((p === ')' || p === ']') && stack.length > 1) add(stack[stack.length - 2], stack.pop()!, many);
    else if (/^[A-Z]/.test(p)) add(stack[stack.length - 1], new Map([[p, 1]]), many);
  }
  while (stack.length > 1) add(stack[stack.length - 2], stack.pop()!, 1);
  return stack[0];
}
