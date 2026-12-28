// Mermaid is what most models write when nobody told them of Regent's own
// diagrams. The common kinds are read here and drawn in dots like all others;
// `null` for the rest, which Mermaid draws itself.
import type { PresentSpec } from './presentSpec';
import { validate } from './presentValidate';

type Raw = Record<string, unknown>;
const bare = (s: string) => s.trim().replace(/^["'`]+|["'`]+$/g, '').replace(/<br\s*\/?>/gi, ' ').replace(/&quot;|#quot;/g, '"').replace(/<[^>]+>/g, '').replace(/\*\*|__/g, '').replace(/\s+/g, ' ').trim();
/** Lines that only style or order something. */
const NOISE = /^(?:style|classDef|linkStyle|click|direction|accTitle|accDescr|autonumber|activate|deactivate|%%|end$|note\b|rect\b|loop\b|alt\b|else\b|opt\b|par\b|and\b|critical\b|break\b|box\b|dateFormat|axisFormat|tickInterval|excludes|todayMarker)/i;

const SHAPE = /^(\(\(\(|\(\[|\[\[|\[\(|\(\(|\{\{|\[\/|\[\\|\[|\(|\{|>)([\s\S]*?)(?:\)\)\)|\]\)|\]\]|\)\]|\)\)|\}\}|\/\]|\\\]|\]|\)|\})$/;
const ARROW = /\s*(?:<?(?:--|==|-\.)\s*(?:"([^"]*)"|([^\-=.|>][^|>]*?))\s*(?:-->|==>|\.->|---|===|--[ox])|(?:<?-{2,}[>ox]?|<?={2,}>?|<?-\.+->?|~~~)(?:\s*\|([^|]*)\|)?)\s*/g;

function flow(lines: readonly string[]): Raw {
  const nodes = new Map<string, string>();
  const edges: Raw[] = [];
  const seen = (part: string): string[] => part.split(/\s+&\s+/).flatMap((one) => {
    const m = /^([^\s[({>]+)\s*([\s\S]*?)(?::::\w+)?$/.exec(one.trim());
    if (m === null) return [];
    const [, id, rest] = m;
    const label = SHAPE.exec(rest.trim())?.[2];
    if (label !== undefined || !nodes.has(id)) nodes.set(id, bare(label ?? id) || id);
    return [id];
  });
  for (const line of lines) {
    if (/^subgraph\b/i.test(line)) continue;
    let [at, from]: [number, string[]] = [0, []];
    let label: string | undefined;
    // Arrows inside of a name, as in A["x --> y"], are no arrows.
    const hidden = line.replace(/"[^"]*"|\[[^\]]*\]|\{[^}]*\}|\([^)]*\)/g, (q, i: number) => (/\|\s*$|(?:--|==|-\.)\s*$/.test(line.slice(0, i)) ? q : q.replace(/[-=.~|]/g, '_')));
    for (const m of [...hidden.matchAll(ARROW), undefined]) {
      const to = seen(line.slice(at, m?.index ?? line.length));
      for (const a of from) for (const b of to) edges.push({ from: a, to: b, ...(label ? { label } : {}) });
      if (m === undefined) break;
      from = to;
      label = bare(m[1] ?? m[2] ?? m[3] ?? '');
      at = m.index + m[0].length;
    }
  }
  return { type: 'flow', nodes: [...nodes].map(([id, l]) => ({ id, label: l })), edges };
}

function sequence(lines: readonly string[]): Raw {
  const names = new Map<string, string>();
  const messages: Raw[] = [];
  for (const line of lines) {
    const who = /^(?:participant|actor)\s+(\S+)(?:\s+as\s+(.+))?$/i.exec(line);
    if (who) { names.set(who[1], bare(who[2] ?? who[1])); continue; }
    const m = /^(.+?)\s*(?:<<)?--?>?>?[)x]?\s*[+-]?\s*([^:>\s][^:]*?)\s*:\s*(.*)$/.exec(line);
    if (m) messages.push({ from: m[1].trim(), to: m[2].trim(), text: bare(m[3]) });
  }
  const named = (id: unknown) => names.get(id as string) ?? id;
  return { type: 'sequence', messages: messages.map((m) => ({ ...m, from: named(m.from), to: named(m.to) })) };
}

/** Names by how far they are indented: { label, children }. */
function indented(raw: readonly string[]): Raw | undefined {
  const stack: { deep: number; at: { label: string; children: unknown[] } }[] = [];
  let root: { label: string; children: unknown[] } | undefined;
  for (const line of raw) {
    const text = line.trim().replace(/:::.*$/, '').replace(/^\S*?(?=\(\(|\(\[|\[|\(|\{\{|\)\))/, '');
    if (text === '' || /^(?:::|%%)/.test(line.trim())) continue;
    const at = { label: bare(SHAPE.exec(text)?.[2] ?? text.replace(/^\)+|\(+$/g, '')), children: [] as unknown[] };
    const deep = line.length - line.trimStart().length;
    while (stack.length > 0 && stack[stack.length - 1].deep >= deep) stack.pop();
    if (stack.length > 0) stack[stack.length - 1].at.children.push(at);
    else root ??= at;
    stack.push({ deep, at });
  }
  return root;
}
type Twig = { label: string; children: Twig[] };
const deepest = (t: Twig): number => 1 + Math.max(0, ...t.children.map(deepest));

function states(lines: readonly string[]): Raw {
  const names = new Map<string, string>();
  const [transitions, finals]: [Raw[], string[]] = [[], []];
  const know = (id: string) => { if (!names.has(id)) names.set(id, id); return id; };
  for (const line of lines) {
    const move = /^(\S+)\s*-->\s*([^\s:]+)\s*(?::\s*(.*))?$/.exec(line);
    const as = /^state\s+"([^"]+)"\s+as\s+(\S+)/.exec(line) ?? undefined;
    const told = /^([^\s:]+)\s*:\s*(.+)$/.exec(line);
    if (move) {
      const [, a, b, label] = move;
      if (b === '[*]') { if (a !== '[*]') finals.push(know(a)); }
      else if (a === '[*]') { const rest = new Map(names); names.clear(); know(b); for (const [k, v] of rest) names.set(k, v); }
      else transitions.push({ from: know(a), to: know(b), ...(label ? { label: bare(label) } : {}) });
    } else if (as) names.set(as[2], bare(as[1]));
    else if (told) names.set(told[1], bare(told[2]));
  }
  return { type: 'state', states: [...names].map(([id, label]) => ({ id, label })), transitions, finals };
}

function classes(lines: readonly string[]): Raw {
  const all = new Map<string, { name: string; fields: string[]; methods: string[] }>();
  const links: Raw[] = [];
  const of = (name: string) => { const n = bare(name).replace(/~.*~/, ''); if (!all.has(n)) all.set(n, { name: n, fields: [], methods: [] }); return all.get(n)!; };
  const put = (c: { fields: string[]; methods: string[] }, line: string) => { const text = line.trim().replace(/^[+\-#~]\s*/, ''); if (text !== '' && !text.startsWith('<<')) (text.includes('(') ? c.methods : c.fields).push(text); };
  let open: ReturnType<typeof of> | undefined;
  for (const line of lines) {
    if (open) { if (line === '}') open = undefined; else put(open, line); continue; }
    const box = /^class\s+([^\s{[]+)[^{]*(\{)?\s*(\})?$/.exec(line);
    if (box) { const c = of(box[1]); if (box[2] && !box[3]) open = c; continue; }
    const link = /^(\S+)\s*(?:"[^"]*"\s*)?(<\|--|<\|\.\.|--\|>|\.\.\|>|\*--|--\*|o--|--o|-->|<--|\.\.>|<\.\.|--|\.\.)\s*(?:"[^"]*"\s*)?([^\s:]+)\s*(?::\s*(.*))?$/.exec(line);
    if (link) {
      const [, a, sign, b, label] = link;
      const [left, right] = [of(a).name, of(b).name];
      const kind = sign.includes('|') ? 'inherits' : /[*o]/.test(sign) ? 'has' : 'uses';
      // The sign points at the parent or the user's target; the whole stands at the diamond.
      const back = sign.startsWith('<') || sign === '--*' || sign === '--o';
      links.push({ from: back ? right : left, to: back ? left : right, kind, ...(label ? { label: bare(label) } : {}) });
      continue;
    }
    const member = /^([^\s:]+)\s*:\s*(.+)$/.exec(line);
    if (member) put(of(member[1]), member[2]);
  }
  return { type: 'class', classes: [...all.values()], links };
}

function tables(lines: readonly string[]): Raw {
  const all = new Map<string, string[]>();
  const links: Raw[] = [];
  let open: string[] | undefined;
  for (const line of lines) {
    if (open) { if (line === '}') open = undefined; else { const [, name] = line.split(/\s+/); if (name) open.push(name); } continue; }
    const box = /^(\S+)\s*\{$/.exec(line);
    if (box) { all.set(bare(box[1]), (open = [])); continue; }
    const m = /^(\S+)\s+([|}o]{2})(?:--|\.\.)([|{o]{2})\s+(\S+)\s*(?::.*)?$/.exec(line);
    if (!m) continue;
    for (const n of [m[1], m[4]]) if (!all.has(bare(n))) all.set(bare(n), []);
    links.push({ from: bare(m[1]), to: bare(m[4]), kind: `${m[2].includes('}') ? 'n' : '1'}:${m[3].includes('{') ? 'n' : '1'}` });
  }
  return { type: 'tables', tables: [...all].map(([name, fields]) => ({ name, fields })), links };
}

/** Lines of "name : a : b" under "section ..." headings. */
function sections(lines: readonly string[]): { name: string; rows: string[][] }[] {
  const out: { name: string; rows: string[][] }[] = [];
  for (const line of lines) {
    const head = /^section\s+(.+)$/i.exec(line);
    if (head) out.push({ name: bare(head[1]), rows: [] });
    else { if (out.length === 0) out.push({ name: '', rows: [] }); out[out.length - 1].rows.push(line.split(':').map(bare)); }
  }
  return out;
}
const list = (s: string) => s.split(',').map(bare).filter(Boolean);

function read(kind: string, lines: readonly string[], raw: readonly string[]): Raw | undefined {
  switch (kind) {
    case 'graph': case 'flowchart': return flow(lines);
    case 'sequencediagram': return sequence(lines);
    case 'statediagram': return states(lines);
    case 'classdiagram': return classes(lines);
    case 'erdiagram': return tables(lines);
    case 'pie': return { type: 'pie', slices: lines.flatMap((l) => { const m = /^"([^"]+)"\s*:\s*([\d.]+)/.exec(l); return m ? [{ name: m[1], value: Number(m[2]) }] : []; }) };
    case 'mindmap': {
      const root = indented(raw) as Twig | undefined;
      if (root === undefined) return undefined;
      return deepest(root) > 3 ? { type: 'tree', title: root.label, root } : { type: 'mindmap', title: root.label, branches: root.children };
    }
    case 'timeline': {
      // A line that begins with a colon says more about the time before it.
      const steps: { label: string; detail: string }[] = [];
      for (const { rows } of sections(lines)) for (const [label, ...more] of rows) {
        if (label === '' && steps.length > 0) steps[steps.length - 1].detail += `, ${more.join(', ')}`;
        else steps.push({ label, detail: more.join(', ') });
      }
      return { type: 'timeline', steps: steps.map((s) => ({ label: s.label, ...(s.detail === '' ? {} : { detail: s.detail.slice(0, 160) }) })) };
    }
    case 'journey': return { type: 'journey', sections: sections(lines).map((s) => ({ name: s.name || 'Steps', steps: s.rows.map(([label, score]) => ({ label, score: Number(score) || 3 })) })) };
    case 'quadrantchart': {
      const axis = (k: string) => lines.find((l) => l.startsWith(k))?.slice(k.length).split('-->').map(bare);
      return { type: 'quadrant', xAxis: axis('x-axis'), yAxis: axis('y-axis'), points: lines.flatMap((l) => { const m = /^(.+?)\s*:\s*\[\s*([\d.]+)\s*,\s*([\d.]+)\s*\]/.exec(l); return m ? [{ label: bare(m[1]), x: Number(m[2]), y: Number(m[3]) }] : []; }) };
    }
    case 'xychart': {
      const names = /^x-axis\s+(?:"[^"]*"\s*|[^[]*)?\[(.*)\]/m.exec(lines.join('\n'))?.[1];
      const rows = lines.flatMap((l) => { const m = /^(bar|line)\s+(?:"[^"]*"\s*)?\[(.*)\]/.exec(l); return m ? [{ line: m[1] === 'line', values: list(m[2]).map(Number) }] : []; });
      const unit = /^y-axis\s+"([^"]+)"/m.exec(lines.join('\n'))?.[1];
      if (names === undefined || rows.length !== 1) return undefined;
      return { type: 'bar', bars: list(names).map((label, i) => ({ label, value: rows[0].values[i] })), line: rows[0].line, unit };
    }
    case 'gitgraph': {
      const commits: Raw[] = [];
      let on = 'main';
      for (const l of lines) {
        const m = /^(commit|branch|checkout|switch|merge)\b\s*(\S+)?(.*)$/.exec(l);
        if (!m) continue;
        const label = /(?:id|tag|msg)\s*:\s*"([^"]*)"/.exec(l)?.[1] ?? '';
        if (m[1] === 'commit') commits.push({ branch: on, label });
        else if (m[1] === 'merge') commits.push({ branch: on, label: label || 'Merge', merge: bare(m[2] ?? '') });
        else on = bare(m[2] ?? on);
      }
      return { type: 'git', commits };
    }
    default: return undefined;
  }
}

export function fromMermaid(code: string): PresentSpec | null {
  // A heading between --- lines may carry the title.
  const front = /^\s*---\s*\n([\s\S]*?)\n\s*---\s*\n/.exec(code);
  const all = code.slice(front?.[0].length ?? 0).replace(/%%\{[\s\S]*?\}%%/g, '').split(/\r?\n/).filter((l) => l.trim() !== '' && !/^\s*%%/.test(l));
  const head = /^\s*([A-Za-z]+)/.exec(all[0] ?? '');
  if (head === null) return null;
  const kind = head[1].toLowerCase();
  let title = /^\s*title:\s*(.+)$/m.exec(front?.[1] ?? '')?.[1] ?? /\btitle\s+(.+)$/i.exec(all[0])?.[1] ?? '';
  // "graph TD; A-->B" stands on one line.
  const first = all[0].split(';').slice(1).join(';');
  const rest = [first, ...all.slice(1)].filter((l) => l.trim() !== '');
  const lines = (kind === 'graph' || kind === 'flowchart' ? rest.flatMap((l) => l.split(/;(?=(?:[^"]*"[^"]*")*[^"]*$)/)) : rest).map((l) => l.trim()).filter((l) => {
    const own = /^title\s+(.+)$/i.exec(l);
    if (own) title = own[1];
    return l !== '' && own === null && (kind === 'mindmap' || kind === 'classdiagram' || kind === 'erdiagram' || !NOISE.test(l));
  });
  const got = read(kind, lines, all.slice(1));
  if (got === undefined) return null;
  const name = bare(title).slice(0, 100) || (typeof got.title === 'string' ? got.title.slice(0, 100) : '');
  const spec = validate({ ...got, title: name });
  // Without a name it stands there without one.
  return spec === null ? null : { ...spec, title: name };
}
