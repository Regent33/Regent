// Reads the XML of Office files into plain objects. Names lose their prefix
// (`w:p` is `p`); of the attributes only `r:` keeps it, because `id` and `r:id`
// stand side by side. No DTD and no entity of the file's own is ever followed.
export interface XmlNode {
  readonly name: string;
  readonly attrs: Readonly<Record<string, string>>;
  readonly kids: XmlNode[];
  /** The words right inside it. */
  text: string;
}

const NAMED: Record<string, string> = { lt: '<', gt: '>', amp: '&', quot: '"', apos: "'" };
const plain = (text: string) =>
  text.includes('&')
    ? text.replace(/&(?:#x([0-9a-f]{1,6})|#(\d{1,7})|(\w+));/gi, (all, hex, dec, name) => {
        if (name !== undefined) return NAMED[name] ?? all;
        const code = hex === undefined ? Number(dec) : Number.parseInt(hex, 16);
        return code <= 0x10ffff ? String.fromCodePoint(code) : all;
      })
    : text;

const local = (name: string) => name.slice(name.indexOf(':') + 1);

function attributes(tag: string): Record<string, string> {
  const found: Record<string, string> = {};
  for (const [, name, a, b] of tag.matchAll(/([\w.:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')/g)) {
    if (!name!.startsWith('xmlns')) found[name!.startsWith('r:') ? name! : local(name!)] = plain(a ?? b ?? '');
  }
  return found;
}

/** Where the tag that starts at `from` ends: a `>` inside quotes is not it. */
function tagEnd(xml: string, from: number): number {
  let quote = '';
  for (let i = from + 1; i < xml.length; i++) {
    const c = xml[i]!;
    if (quote !== '') quote = c === quote ? '' : quote;
    else if (c === '"' || c === "'") quote = c;
    else if (c === '>') return i;
  }
  return -1;
}

/** Real files stay under a hundred; more is made to break something. */
const DEEPEST = 400;

/** The whole file as one node that holds its first one. A cut-off file gives what is there. */
export function parseXml(xml: string): XmlNode {
  const root: XmlNode = { name: '', attrs: {}, kids: [], text: '' };
  const open = [root];
  let at = 0;
  for (;;) {
    const lt = xml.indexOf('<', at);
    if (lt === -1) return root;
    const top = open[open.length - 1]!;
    if (lt > at) top.text += plain(xml.slice(at, lt));
    const next = xml[lt + 1];
    if (next === '!' || next === '?') {
      const [start, end] = xml.startsWith('<!--', lt) ? [4, '-->'] : xml.startsWith('<![CDATA[', lt) ? [9, ']]>'] : [2, '>'];
      const close = xml.indexOf(end, lt + start);
      if (close === -1) return root;
      if (start === 9) top.text += xml.slice(lt + 9, close);
      at = close + end.length;
      continue;
    }
    const gt = tagEnd(xml, lt);
    if (gt === -1) return root;
    at = gt + 1;
    if (next === '/') {
      if (open.length > 1) open.pop();
      continue;
    }
    const alone = xml[gt - 1] === '/';
    const tag = xml.slice(lt + 1, alone ? gt - 1 : gt);
    const space = tag.search(/\s/);
    const node: XmlNode = {
      name: local(space === -1 ? tag : tag.slice(0, space)),
      attrs: space === -1 ? {} : attributes(tag.slice(space)),
      kids: [],
      text: '',
    };
    top.kids.push(node);
    if (!alone && open.push(node) > DEEPEST) throw new Error('nested too deep');
  }
}

/** The first node at a path of names: `at(slide, 'cSld/bg/bgPr')`. */
export function at(node: XmlNode | undefined, path: string): XmlNode | undefined {
  let here = node;
  for (const name of path.split('/')) here = here?.kids.find((kid) => kid.name === name);
  return here;
}

export const every = (node: XmlNode | undefined, name: string): XmlNode[] => node?.kids.filter((kid) => kid.name === name) ?? [];

/** Every node of that name, however deep. */
export function deep(node: XmlNode | undefined, name: string): XmlNode[] {
  return node?.kids.flatMap((kid) => (kid.name === name ? [kid, ...deep(kid, name)] : deep(kid, name))) ?? [];
}

export const num = (text: string | undefined, otherwise = 0): number => {
  const n = Number(text);
  return text === undefined || text === '' || !Number.isFinite(n) ? otherwise : n;
};

/** An on/off tag: there and not switched off. */
export const isOn = (node: XmlNode | undefined): boolean => node !== undefined && !/^(0|false|off|none)$/.test(node.attrs.val ?? '1');
