'use client';
// A PowerPoint file, slide under slide. Movement, sound and notes are left out.
import { readOffice } from '../../data/officeFile';
import { type Deck, readSlides } from '../../domain/office/slides';
import { useRead } from '../../viewmodels/useRead';
import { CantShow, Waiting } from './CantShow';
import { Pages } from './Pages';
import { SlideShape } from './SlideShape';

function SlidePage({ deck, name, i, width }: { deck: Deck; name: string; i: number; width: number }) {
  const read = useRead(`${name} ${i}`, () => deck.slide(i));
  // A slide that can't be read stays white; the others go on.
  if (read.state !== 'ready') return null;
  const { back, shapes } = read.value;
  return (
    <div
      className="absolute top-0 left-0 origin-top-left overflow-hidden select-text"
      style={{ width: deck.width, height: deck.height, background: back, transform: `scale(${width / deck.width})` }}
    >
      {shapes.map((shape, n) => (
        <SlideShape key={n} shape={shape} />
      ))}
    </div>
  );
}

export function SlidesView({ rel, path }: { rel: string; path: string }) {
  const read = useRead(
    rel,
    () => readOffice(rel, readSlides),
    (file) => file.close(),
  );
  if (read.state === 'loading') return <Waiting />;
  if (read.state === 'failed') return <CantShow cause={read.cause} path={path} />;
  const deck = read.value.value;
  if (deck.count === 0) return <CantShow path={path} />;
  return (
    <Pages count={deck.count} natural={deck.width} sizeOf={() => deck} slides>
      {(i, width) => <SlidePage deck={deck} name={rel} i={i} width={width} />}
    </Pages>
  );
}
