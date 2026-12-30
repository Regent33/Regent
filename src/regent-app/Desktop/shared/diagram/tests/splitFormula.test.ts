// A formula taken apart: the tree says what a teacher would say, and its values
// are those one gets by hand.
import { describe, expect, test } from 'bun:test';
import { type Part, splitFormula } from '../splitFormula';

const letters = (o: Record<string, number>) => new Map(Object.entries(o));
const tree = (p: Part): string => `${p.role === '' ? '' : `${p.role} `}${p.what || p.tex}${p.kids.length > 0 ? ` [${p.kids.map(tree).join(', ')}]` : ''}`;
const worth = (tex: string, o: Record<string, number> = {}) => splitFormula(tex).worth(letters(o)).map((v) => Math.round(v * 1e6) / 1e6);

describe('what it is made of', () => {
  const says: Record<string, string> = {
    'x = \\frac{a}{2b}': 'equation [left side x, right side fraction [top a, bottom product [start with 2, times b]]]',
    'E = mc^2': 'equation [left side E, right side product [start with m, times square [base c, exponent 2]]]',
    'x = (-b + sqrt(b^2 - 4*a*c)) / (2*a)':
      'equation [left side x, right side quotient [start with sum [minus b, plus square root [under the root difference [start with square [base b, exponent 2], minus product [start with 4, times a, times c]]]], divided by product [start with 2, times a]]]',
    '\\sum_{n=1}^{10} n^2': 'sum of many [from equation [left side n, right side 1], to 10, what is added up square [base n, exponent 2]]',
    '\\int_0^2 x^2 + 1 dx': 'integral [from 0, to 2, what is added up sum [start with square [base x, exponent 2], plus 1]]',
    '\\sin(2x) + 1': 'sum [start with sine [of product [start with 2, times x]], plus 1]',
    '\\sin 2x + 1': 'sum [start with sine [of product [start with 2, times x]], plus 1]',
    '\\lim_{x \\to 0} \\frac{\\sin x}{x}': 'limit [as statement [left side x, right side 0], of fraction [top sine [of x], bottom x]]',
    'f(x) = a(x + 1)': 'equation [left side function, right side product [start with a, times sum [start with x, plus 1]]]',
    'x_1 < 3': 'inequality [left side x_1, right side 3]',
  };
  for (const [tex, want] of Object.entries(says)) test(tex, () => expect(tree(splitFormula(tex))).toBe(want));
});

describe('what it is worth', () => {
  test('both answers of a quadratic equation, and the letter gets them', () => {
    const p = splitFormula('x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}');
    const abc = letters({ a: 1, b: -3, c: 2 });
    expect(p.kids.map((k) => k.worth(abc))).toEqual([[2, 1], [2, 1]]);
  });
  const by: readonly [string, Record<string, number>, number[]][] = [
    ['3 + 4 \\times (2 - 1)^2', {}, [7]],
    ['20 / 4 / 5', {}, [1]],
    ['-2^2', {}, [-4]],
    ['\\sum_{n=1}^{10} n^2', {}, [385]],
    ['\\prod_{k=1}^{5} k', {}, [120]],
    ['\\int_0^2 x^2 + 1 dx', {}, [4.666667]],
    ['\\int_{0}^{\\pi} \\sin(x) dx', {}, [2]],
    ['5!', {}, [120]],
    ['\\binom{49}{6}', {}, [13983816]],
    ['\\sin(30^\\circ)', {}, [0.5]],
    ['\\log_2(8) + \\sqrt[3]{-27}', {}, [0]],
    ['|{-3}| \\cdot 50%', {}, [1.5]],
    ['\\sqrt{x}', { x: -1 }, []],
    ['a + b', { a: 1 }, []],
    ['v_0 t', { v_0: 3, t: 4 }, [12]],
    ['2\\pi r', { r: 1 }, [6.283185]],
  ];
  for (const [tex, o, want] of by) test(`${tex} = ${want.join(' or ') || 'no number'}`, () => expect(worth(tex, o)).toEqual(want));
});

test('nothing it is given stops it or keeps it busy', () => {
  const odd = ['', '}{', '((((', '\\frac', '\\frac{1', '\\sqrt[', '^_^', '\\int d', 'a = = b', '\\begin{pmatrix}1&2\\\\3&4\\end{pmatrix} x', '|a', ')(', '\\unknown{x}', '…,,,;', 'P(A|B) = \\frac{P(B|A) P(A)}{P(B)}', '('.repeat(300), 'x^'.repeat(300), '\\frac'.repeat(200), '|'.repeat(300)];
  const start = performance.now();
  for (const tex of odd) expect(() => splitFormula(tex).worth(new Map())).not.toThrow();
  expect(performance.now() - start).toBeLessThan(500);
});
