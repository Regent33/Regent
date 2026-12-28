// The things on a slide, its layout and its master: where each stands, its
// outline, fill and line, and what is in it.
import { type Chart, chartOf } from './chart';
import { type Paint, type Theme, colorIn, fillOf } from './color';
import type { Link, Parts } from './parts';
import { type Form, formOf } from './slideForms';
import { type SlideTable, slideTable } from './slideTable';
import { type Body, bodyOf } from './slideText';
import { type XmlNode, at, deep, every, num } from './xml';

export interface Place {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly turn: number;
  readonly flipX: boolean;
  readonly flipY: boolean;
}
export interface Stroke {
  readonly color: string;
  readonly width: number;
  readonly dashed: boolean;
  readonly start: boolean;
  readonly end: boolean;
}
export interface Shape {
  readonly place: Place;
  readonly form: Form;
  readonly alt: string;
  readonly fill?: string;
  readonly stroke?: Stroke;
  readonly body?: Body;
  /** `crop`: how much of the picture is cut off at the left, top, right and bottom, 0 to 1. */
  readonly picture?: { readonly url: string; readonly crop: readonly number[]; readonly alpha: number };
  readonly table?: SlideTable;
  readonly chart?: Chart;
}

/** A slide, or the layout or master under it. */
export interface Layer {
  readonly root: XmlNode | undefined;
  readonly links: Readonly<Record<string, Link>>;
  readonly path: string;
}
export const px = (emu: string | undefined) => num(emu) / 9525;
const HOLDERS: Record<string, string> = { ctrTitle: 'title', subTitle: 'body', obj: 'body' };

function strokeOf(node: XmlNode | undefined, paint: Paint, self?: string): Stroke | undefined {
  const color = fillOf(node, paint);
  if (color === 'none' || (color === undefined && self === undefined)) return undefined;
  const dash = at(node, 'prstDash')?.attrs.val ?? 'solid';
  const tip = (end: string) => !['none', undefined].includes(at(node, end)?.attrs.type);
  return {
    color: color?.startsWith('#') ? color : (self ?? '#000000'),
    width: Math.max(0.75, px(node?.attrs.w ?? '9525')),
    dashed: dash !== 'solid',
    start: tip('headEnd'),
    end: tip('tailEnd'),
  };
}

interface Frame {
  readonly at: (x: number, y: number) => readonly [number, number];
  readonly sx: number;
  readonly sy: number;
}
const FLAT: Frame = { at: (x, y) => [x, y], sx: 1, sy: 1 };

function placeOf(xfrm: XmlNode | undefined, frame: Frame): Place | undefined {
  const [off, ext] = [at(xfrm, 'off')?.attrs, at(xfrm, 'ext')?.attrs];
  if (off === undefined || ext === undefined) return undefined;
  const [x, y] = frame.at(px(off.x), px(off.y));
  return {
    x,
    y,
    w: px(ext.cx) * frame.sx,
    h: px(ext.cy) * frame.sy,
    turn: num(xfrm?.attrs.rot) / 60_000,
    flipX: xfrm?.attrs.flipH === '1',
    flipY: xfrm?.attrs.flipV === '1',
  };
}

type Drawn = Shape & { readonly title?: boolean };

export class Drawer {
  constructor(
    readonly parts: Parts,
    readonly paint: { theme: Theme; names: Record<string, string>; fonts: Record<string, string> },
    readonly layout: Layer,
    readonly master: Layer,
    readonly usual: XmlNode | undefined,
  ) {}

  back(layers: readonly Layer[]): string {
    for (const { root, links } of layers) {
      const bg = at(root, 'cSld/bg');
      const fill =
        fillOf(at(bg, 'bgPr'), this.#paint(links), (id) => this.#picture(links, id)) ??
        colorIn(at(bg, 'bgRef'), this.paint.theme, this.paint.names);
      if (fill !== undefined && fill !== 'none') return fill;
    }
    return '#FFFFFF';
  }

  #paint(links: Layer['links']): Paint {
    return {
      ...this.paint,
      href: (id) => {
        const link = links[id];
        return link?.outside && /^(https?|mailto):/i.test(link.target) ? link.target : undefined;
      },
    };
  }
  #picture(links: Layer['links'], id: string): string | undefined {
    const link = links[id];
    return link === undefined || link.outside ? undefined : this.parts.picture(link.target);
  }

  /** `bare`: what lies on a layout or master without being a place to fill in. */
  async shapes(from: Layer, bare: boolean): Promise<Drawn[]> {
    return this.#tree(at(from.root, 'cSld/spTree'), from, bare, FLAT);
  }

  async #tree(tree: XmlNode | undefined, from: Layer, bare: boolean, frame: Frame): Promise<Drawn[]> {
    const out: Drawn[] = [];
    for (const kid of tree?.kids ?? []) {
      if (kid.name === 'grpSp') out.push(...(await this.#tree(kid, from, bare, inner(at(kid, 'grpSpPr/xfrm'), frame))));
      else if (kid.name === 'AlternateContent') {
        const known = every(kid, 'Choice').find((c) => /^(a14|p14|wps|v)$/.test(c.attrs.Requires ?? ''));
        out.push(...(await this.#tree(known ?? at(kid, 'Fallback'), from, bare, frame)));
      } else if (['sp', 'pic', 'cxnSp', 'graphicFrame'].includes(kid.name)) {
        const shape = await this.#shape(kid, from, bare, frame);
        if (shape !== undefined) out.push(shape);
      }
    }
    return out;
  }

  /** The place of the same kind on the layout or master, whose look a slide's takes over. */
  #holder(layer: Layer, ph: XmlNode['attrs'], byNumber: boolean): XmlNode | undefined {
    const all = deep(at(layer.root, 'cSld/spTree'), 'sp')
      .map((sp) => [sp, at(sp, 'nvSpPr/nvPr/ph')?.attrs] as const)
      .filter(([, one]) => one !== undefined);
    const kind = (attrs: XmlNode['attrs'] | undefined) => HOLDERS[attrs?.type ?? 'obj'] ?? attrs?.type;
    return (
      (byNumber && ph.idx !== undefined ? all.find(([, one]) => one!.idx === ph.idx) : undefined)?.[0] ??
      all.find(([, one]) => (one!.type ?? 'obj') === (ph.type ?? 'obj'))?.[0] ??
      all.find(([, one]) => kind(one) === kind(ph))?.[0]
    );
  }

  async #shape(node: XmlNode, from: Layer, bare: boolean, frame: Frame): Promise<Drawn | undefined> {
    const about = node.kids.find((kid) => kid.name.startsWith('nv'));
    const ph = at(about, 'nvPr/ph')?.attrs;
    if ((bare && ph !== undefined) || at(about, 'cNvPr')?.attrs.hidden === '1') return undefined;
    const above = ph === undefined ? [] : [this.#holder(this.master, ph, false), this.#holder(this.layout, ph, true)];
    const spPr = at(node, 'spPr');
    const props = [spPr, ...above.map((one) => at(one, 'spPr')).reverse()];
    const place = placeOf(at(node, 'xfrm'), frame) ?? props.map((one) => placeOf(at(one, 'xfrm'), frame)).find(Boolean);
    if (place === undefined) return undefined;
    const paint = this.#paint(from.links);
    const picture = (id: string) => this.#picture(from.links, id);
    const base = { place, alt: at(about, 'cNvPr')?.attrs.descr ?? '' };
    if (node.name === 'graphicFrame') {
      const data = at(node, 'graphic/graphicData');
      const chart = from.links[deep(data, 'chart')[0]?.attrs['r:id'] ?? ''];
      const drawn = chart === undefined ? undefined : chartOf((await this.parts.xml(chart.target))?.root, this.paint.theme);
      const table = at(data, 'tbl');
      return {
        ...base,
        form: { kind: 'box', radius: 0 },
        ...(drawn === undefined ? {} : { chart: drawn }),
        ...(table === undefined ? {} : { table: slideTable(table, paint, [this.usual]) }),
      };
    }
    const form = formOf(props.find((one) => at(one, 'prstGeom') ?? at(one, 'custGeom')) ?? spPr, place.w, place.h);
    const ref = (name: string) => {
      const one = at(node, `style/${name}`);
      return num(one?.attrs.idx, 1) === 0 ? undefined : colorIn(one, this.paint.theme, this.paint.names);
    };
    const fill = props.map((one) => fillOf(one, paint, picture)).find((one) => one !== undefined) ?? ref('fillRef');
    const stroke = strokeOf(props.map((one) => at(one, 'ln')).find(Boolean), paint, ref('lnRef'));
    const looks = {
      ...base,
      form,
      ...(fill === undefined || fill === 'none' || ('open' in form && form.open) ? {} : { fill }),
      ...(stroke === undefined ? {} : { stroke }),
    };
    if (node.name === 'pic') {
      const [blip, cut] = [at(node, 'blipFill/blip'), at(node, 'blipFill/srcRect')?.attrs];
      const url = picture(blip?.attrs['r:embed'] ?? '');
      const crop = ['l', 't', 'r', 'b'].map((side) => num(cut?.[side]) / 100_000);
      return url === undefined
        ? looks
        : { ...looks, picture: { url, crop, alpha: num(at(blip, 'alphaModFix')?.attrs.amt, 100_000) / 100_000 } };
    }
    const kind = ph === undefined ? 'other' : (HOLDERS[ph.type ?? 'obj'] ?? ph.type);
    const text = at(this.master.root, `txStyles/${kind === 'title' || kind === 'body' ? kind : 'other'}Style`);
    const words = ref('fontRef');
    const said =
      words === undefined
        ? undefined
        : ({
            name: 'defRPr',
            attrs: {},
            text: '',
            kids: [
              {
                name: 'solidFill',
                attrs: {},
                text: '',
                kids: [{ name: 'srgbClr', attrs: { val: words.slice(1, 7) }, text: '', kids: [] }],
              },
            ],
          } satisfies XmlNode);
    const body = bodyOf(
      at(node, 'txBody'),
      [this.usual, text, ...above.map((one) => at(one, 'txBody/lstStyle'))],
      above.map((one) => at(one, 'txBody/bodyPr')),
      paint,
      said,
    );
    return { ...looks, ...(body === undefined ? {} : { body }), ...(kind === 'title' ? { title: true } : {}) };
  }
}

/** The space inside a group: its children count in a frame of their own. */
function inner(xfrm: XmlNode | undefined, frame: Frame): Frame {
  const [off, ext, from, size] = ['off', 'ext', 'chOff', 'chExt'].map((name) => at(xfrm, name)?.attrs ?? {});
  const [sx, sy] = [px(ext!.cx) / (px(size!.cx) || px(ext!.cx) || 1) || 1, px(ext!.cy) / (px(size!.cy) || px(ext!.cy) || 1) || 1];
  return {
    sx: frame.sx * sx,
    sy: frame.sy * sy,
    at: (x, y) => frame.at(px(off!.x) + (x - px(from!.x)) * sx, px(off!.y) + (y - px(from!.y)) * sy),
  };
}
