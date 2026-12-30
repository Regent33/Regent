// The signs of maths as a model writes them in TeX, and how a formula is cut
// into its smallest pieces. Shared by the one who sets a formula in type
// (print/tex.ts) and the one who takes it apart (splitFormula.ts).

export const SIGNS: Record<string, string> = {
  alpha: 'α', beta: 'β', gamma: 'γ', delta: 'δ', epsilon: 'ε', varepsilon: 'ε', zeta: 'ζ', eta: 'η', theta: 'θ', iota: 'ι', kappa: 'κ', lambda: 'λ', mu: 'μ', nu: 'ν', xi: 'ξ',
  pi: 'π', rho: 'ρ', sigma: 'σ', tau: 'τ', phi: 'φ', varphi: 'φ', chi: 'χ', psi: 'ψ', omega: 'ω', Gamma: 'Γ', Delta: 'Δ', Theta: 'Θ', Lambda: 'Λ', Xi: 'Ξ', Pi: 'Π', Sigma: 'Σ',
  Phi: 'Φ', Psi: 'Ψ', Omega: 'Ω', cdot: '·', times: '×', div: '÷', pm: '±', mp: '∓', le: '≤', leq: '≤', ge: '≥', geq: '≥', ne: '≠', neq: '≠', approx: '≈', equiv: '≡', sim: '~',
  propto: '∝', to: '→', rightarrow: '→', leftarrow: '←', Rightarrow: '⇒', implies: '⇒', Leftrightarrow: '⇔', iff: '⇔', rightleftharpoons: '⇌', infty: '∞', partial: '∂', nabla: '∇',
  in: '∈', notin: '∉', subset: '⊂', cup: '∪', cap: '∩', forall: '∀', exists: '∃', angle: '∠', degree: '°', circ: '°', perp: '⊥', parallel: '∥', hbar: 'ħ', ell: 'ℓ', ldots: '…', cdots: '⋯', dots: '…',
  mid: '|', vert: '|', prime: '′', emptyset: '∅', uparrow: '↑', downarrow: '↓', quad: '  ', qquad: '    ', ',': ' ', ';': ' ', ':': ' ', ' ': ' ', '!': '', '%': '%', '{': '{', '}': '}', _: '_', '$': '$', '&': '&',
};
export const BIG: Record<string, string> = { sum: 'Σ', prod: 'Π', int: '∫', oint: '∮', iint: '∬', bigcup: '∪' };

/** Words, commands, and names a model also writes without their backslash. */
const NAMES = /\\(?:text|mathrm|mathbf|mathit|operatorname|ce|mathbb)\s*\{[^}]*\}|\\[A-Za-z]+|(?<![A-Za-z])(sqrt|sin|cos|tan|cot|arcsin|arccos|arctan|sinh|cosh|tanh|ln|log|exp|lim|sum|int|pi|alpha|beta|gamma|theta|lambda|sigma|omega|infty|Delta)(?![A-Za-z])/g;

/** From "x = sqrt(b^2)" or TeX with all its trimmings to plain, regular TeX. */
export function tidy(text: string): string {
  const s = text.trim().replace(/^\$+|\$+$|^\\[([]|\\[)\]]$/g, '').replace(NAMES, (m, name?: string) => (name === undefined ? m : `\\${name}`))
    .replace(/\\(?:left|right)\.|\\(?:left|right|big|Big|bigl|bigr|displaystyle|limits|nolimits)(?![A-Za-z])\s*/g, '').replace(/\*\*/g, '^').replace(/(?<!\\)\*/g, '·').replace(/-/g, '−').replace(/<=/g, '≤').replace(/>=/g, '≥');
  // A root written with round brackets.
  let out = s;
  for (let at = out.search(/\\sqrt\s*\(/); at !== -1; at = out.search(/\\sqrt\s*\(/)) {
    const open = out.indexOf('(', at);
    let [i, deep] = [open, 0];
    do { deep += out[i] === '(' ? 1 : out[i] === ')' ? -1 : 0; i++; } while (deep > 0 && i < out.length);
    out = `${out.slice(0, open)}{${out.slice(open + 1, deep === 0 ? i - 1 : i)}}${out.slice(i)}`;
  }
  return out;
}
export const tokensOf = (text: string): string[] => tidy(text).match(/\\begin\{[^}]*\}[\s\S]*?\\end\{[^}]*\}|\\[A-Za-z]+|\\.|\d+(?:[.,]\d+)*|[^\s]|\s+/g) ?? [];
/** "\\lambda" as λ. */
export const plainSign = (s: string): string => s.trim().replace(/^\$+|\$+$/g, '').replace(/\\([A-Za-z]+)/g, (_, n: string) => SIGNS[n] ?? BIG[n] ?? n).replace(/[{}\s]/g, '');
