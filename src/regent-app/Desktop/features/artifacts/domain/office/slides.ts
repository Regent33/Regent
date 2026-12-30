// A PowerPoint file as slides to draw. What a slide doesn't say itself comes
// from its layout, and what that doesn't say from the master.
import { themeOf } from './color';
import { type Parts, linked } from './parts';
import { type Layer, type Shape, Drawer, px } from './slideShapes';
import { at, every } from './xml';

const EMPTY: Layer = { root: undefined, links: {}, path: '' };

export interface Slide {
  readonly back: string;
  readonly shapes: readonly Shape[];
  readonly title: string;
}
export interface Deck {
  readonly width: number;
  readonly height: number;
  readonly count: number;
  slide(i: number): Promise<Slide>;
}

export async function readSlides(parts: Parts): Promise<Deck> {
  const main = (await linked(parts, '', 'officeDocument')) ?? 'ppt/presentation.xml';
  const deck = at((await parts.xml(main))?.root, 'presentation');
  if (deck === undefined) throw new Error('no slides in this file');
  const links = await parts.links(main);
  const paths = every(at(deck, 'sldIdLst'), 'sldId').flatMap((id) => links[id.attrs['r:id'] ?? '']?.target ?? []);
  const size = at(deck, 'sldSz')?.attrs;
  const layer = async (path: string | undefined): Promise<Layer> =>
    path === undefined ? EMPTY : { root: (await parts.xml(path))?.root.kids[0], links: await parts.links(path), path };

  return {
    width: px(size?.cx) || 960,
    height: px(size?.cy) || 720,
    count: paths.length,
    async slide(i) {
      const slide = await layer(paths[i]);
      const layout = await layer(await linked(parts, slide.path, 'slideLayout'));
      const master = await layer(await linked(parts, layout.path, 'slideMaster'));
      const themePath = await linked(parts, master.path, 'theme');
      const theme = themePath === undefined ? undefined : (await parts.xml(themePath))?.root;
      const font = (kind: string) => at(theme, `theme/themeElements/fontScheme/${kind}Font/latin`)?.attrs.typeface ?? '';
      const paint = {
        theme: themeOf(theme),
        names: { ...at(master.root, 'clrMap')?.attrs, ...at(slide.root, 'clrMapOvr/overrideClrMapping')?.attrs },
        fonts: { major: font('major'), minor: font('minor') },
      };
      const drawer = new Drawer(parts, paint, layout, master, at(deck, 'defaultTextStyle'));
      const under =
        slide.root?.attrs.showMasterSp === '0'
          ? []
          : [...(layout.root?.attrs.showMasterSp === '0' ? [] : await drawer.shapes(master, true)), ...(await drawer.shapes(layout, true))];
      const own = await drawer.shapes(slide, false);
      const title = own
        .find((shape) => shape.title)
        ?.body?.lines.map((line) => line.runs.map((run) => run.text).join(''))
        .join(' ');
      return { back: drawer.back([slide, layout, master]), shapes: [...under, ...own], title: title ?? '' };
    },
  };
}
