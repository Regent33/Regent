import { expect, test } from 'bun:test';
import { fakeParts } from './fakeParts';
import { formOf } from './slideForms';
import { readSlides } from './slides';
import { at, parseXml } from './xml';

const place = (x: number, y: number, w: number, h: number) =>
  `<a:xfrm><a:off x="${x * 9525}" y="${y * 9525}"/><a:ext cx="${w * 9525}" cy="${h * 9525}"/></a:xfrm>`;
const words = (text: string, look = '') => `<p:txBody><a:bodyPr/><a:p>${look}<a:r><a:t>${text}</a:t></a:r></a:p></p:txBody>`;
const shape = (inside: string, ph = '') => `<p:sp><p:nvSpPr><p:cNvPr id="2" name="x"/><p:nvPr>${ph}</p:nvPr></p:nvSpPr>${inside}</p:sp>`;
const page = (name: string, tree: string, more = '') =>
  `<p:${name}><p:cSld>${more}<p:spTree>${tree}</p:spTree></p:cSld><p:clrMap bg1="lt1" tx1="dk1"/>${name === 'sldMaster' ? '<p:txStyles><p:titleStyle><a:lvl1pPr algn="ctr"><a:defRPr sz="4400"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill></a:defRPr></a:lvl1pPr></p:titleStyle></p:txStyles>' : ''}</p:${name}>`;
const deck = (tree: string) =>
  readSlides(
    fakeParts(
      {
        'ppt/presentation.xml':
          '<p:presentation><p:sldIdLst><p:sldId r:id="b"/><p:sldId r:id="a"/></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>',
        'ppt/slides/slide1.xml': page('sld', shape(words('Second'), '<p:ph type="title"/>')),
        'ppt/slides/slide2.xml': page('sld', tree, '<p:bg><p:bgPr><a:solidFill><a:srgbClr val="FBF7F0"/></a:solidFill></p:bgPr></p:bg>'),
        'ppt/slideLayouts/l.xml': page(
          'sldLayout',
          shape(`<p:spPr>${place(10, 20, 300, 80)}</p:spPr>${words('Click to add')}`, '<p:ph type="title"/>') +
            shape(`<p:spPr>${place(0, 700, 1280, 20)}<a:solidFill><a:schemeClr val="accent1"/></a:solidFill></p:spPr>`),
        ),
        'ppt/slideMasters/m.xml': page('sldMaster', ''),
        'ppt/theme/t.xml':
          '<a:theme><a:themeElements><a:clrScheme><a:dk1><a:srgbClr val="20302E"/></a:dk1><a:accent1><a:srgbClr val="A4530E"/></a:accent1></a:clrScheme></a:themeElements></a:theme>',
      },
      {
        '': { r: 'officeDocument ppt/presentation.xml' },
        'ppt/presentation.xml': { a: 'slide slides/slide1.xml', b: 'slide slides/slide2.xml' },
        'ppt/slides/slide1.xml': { l: 'slideLayout ../slideLayouts/l.xml' },
        'ppt/slides/slide2.xml': {
          l: 'slideLayout ../slideLayouts/l.xml',
          p: 'image ../media/pier.png',
          far: 'image https://example.org/spy.png',
        },
        'ppt/slideLayouts/l.xml': { m: 'slideMaster ../slideMasters/m.xml' },
        'ppt/slideMasters/m.xml': { t: 'theme ../theme/t.xml' },
      },
    ),
  );

test('slides come in the order of the show, and take place and looks from layout and master', async () => {
  const show = await deck(shape(words('First'), '<p:ph type="title"/>'));
  expect([show.count, show.width, show.height]).toEqual([2, 1280, 720]);
  const first = await show.slide(0);
  expect([first.title, first.back, (await show.slide(1)).title]).toEqual(['First', '#FBF7F0', 'Second']);
  // The bar of the layout lies under the slide's own title; its "Click to add" is no part of the slide.
  const [bar, title] = first.shapes;
  expect([first.shapes.length, bar!.fill, bar!.place.y]).toEqual([2, '#A4530E', 700]);
  expect(title!.place).toMatchObject({ x: 10, y: 20, w: 300, h: 80 });
  expect(title!.body!.lines[0]!.css.textAlign).toBe('center');
  expect(title!.body!.lines[0]!.runs[0]!.css).toMatchObject({ color: '#20302E', fontSize: '58.67px' });
});

test('a group puts its shapes into its own space, and only pictures in the file are shown', async () => {
  const pic = (id: string) =>
    `<p:pic><p:nvPicPr><p:cNvPr id="3" name="p" descr="The pier"/></p:nvPicPr><p:blipFill><a:blip r:embed="${id}"/><a:srcRect l="25000" r="25000"/></p:blipFill><p:spPr>${place(100, 100, 200, 100)}</p:spPr></p:pic>`;
  const group = `<p:grpSp><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="952500" cy="952500"/><a:chOff x="952500" y="952500"/><a:chExt cx="1905000" cy="1905000"/></a:xfrm></p:grpSpPr>${pic('p')}</p:grpSp>`;
  const { shapes } = await (await deck(group + pic('far'))).slide(0);
  expect(shapes[1]!.place).toMatchObject({ x: 0, y: 0, w: 100, h: 50 });
  expect([shapes[1]!.picture, shapes[1]!.alt, shapes[2]!.picture]).toEqual([
    { url: 'blob:ppt/media/pier.png', crop: [0.25, 0, 0.25, 0], alpha: 1 },
    'The pier',
    undefined,
  ]);
});

test('lists on a slide count and show their signs', async () => {
  const item = (text: string, say: string) =>
    `<a:p><a:pPr marL="342900" indent="-342900">${say}</a:pPr><a:r><a:t>${text}</a:t></a:r></a:p>`;
  const list =
    item('a', '<a:buAutoNum type="arabicPeriod" startAt="4"/>') +
    item('b', '<a:buAutoNum type="arabicPeriod" startAt="4"/>') +
    item('c', '<a:buChar char="•"/>') +
    item('d', '<a:buNone/>');
  const { shapes } = await (await deck(shape(`<p:spPr>${place(0, 0, 9, 9)}</p:spPr><p:txBody><a:bodyPr/>${list}</p:txBody>`))).slide(0);
  expect(shapes[1]!.body!.lines.map((line) => line.mark?.text)).toEqual(['4.', '5.', '•', undefined]);
});

test('shapes have their outlines, and an unknown one is its box', () => {
  const form = (name: string, guides = '') =>
    formOf(at(parseXml(`<spPr><prstGeom prst="${name}"><avLst>${guides}</avLst></prstGeom></spPr>`), 'spPr'), 100, 50);
  expect(form('roundRect', '<gd name="adj" fmla="val 50000"/>')).toEqual({ kind: 'box', radius: 25 });
  expect(form('ellipse')).toEqual({ kind: 'oval' });
  expect(form('triangle')).toEqual({ kind: 'path', d: 'M50 0L100 50L0 50Z' });
  expect(form('gear9')).toEqual({ kind: 'box', radius: 0 });
  for (const name of 'rightArrow leftArrow upArrow downArrow star4 star5 star6 star8 hexagon octagon chevron donut heart cloud pie arc chord wedgeRectCallout wedgeEllipseCallout mathPlus line'.split(
    ' ',
  )) {
    const { kind, d } = form(name) as { kind: string; d: string };
    expect([name, kind, /NaN|undefined|Infinity/.test(d)]).toEqual([name, 'path', false]);
  }
});
