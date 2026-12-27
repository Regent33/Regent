'use client';
// The paragraphs and tables of a Word file. Everything is made of React's own
// elements: nothing in a file can become markup.
import { type CSSProperties, type ReactNode, createElement, memo } from 'react';
import { openExternal } from '@/shared/infrastructure/opener';
import type { Block, Paragraph, Piece } from '../../domain/office/word';
import type { Table } from '../../domain/office/wordTable';
import type { Edges, ParaLook, RunLook } from '../../domain/office/wordLook';

const SERIF = /times|georgia|garamond|cambria|serif|roman|book|palatino|baskerville/i;
const face = (font: string) =>
  `"${font.replace(/["\\]/g, '')}", ${/courier|consol|mono/i.test(font) ? 'monospace' : SERIF.test(font) ? 'serif' : 'sans-serif'}`;

export function runCss(look: RunLook): CSSProperties {
  const line = [look.under && 'underline', look.strike && 'line-through'].filter(Boolean).join(' ');
  return {
    ...(look.font ? { fontFamily: face(look.font) } : {}),
    ...(look.size === undefined ? {} : { fontSize: look.shift === undefined ? look.size : look.size * 0.65 }),
    fontWeight: look.bold ? 700 : 400,
    fontStyle: look.italic ? 'italic' : 'normal',
    ...(line === '' ? {} : { textDecoration: line }),
    ...(look.color === undefined ? {} : { color: look.color }),
    ...(look.back === undefined ? {} : { backgroundColor: look.back }),
    ...(look.caps ? { textTransform: 'uppercase' } : {}),
    ...(look.shift === undefined ? {} : { verticalAlign: look.shift }),
  };
}

const sides = (edges: Edges | undefined): CSSProperties => ({
  borderTop: edges?.top,
  borderRight: edges?.right,
  borderBottom: edges?.bottom,
  borderLeft: edges?.left,
});

function paraCss(look: ParaLook): CSSProperties {
  return {
    margin: `${look.before ?? 0}px ${look.right ?? 0}px ${look.after ?? 0}px ${look.left ?? 0}px`,
    textAlign: look.align ?? 'left',
    textIndent: look.first ?? 0,
    // Word's "single" is as tall as the font says, about 1.17 of its size.
    lineHeight: look.line === undefined ? 1.17 : look.line.endsWith('px') ? look.line : Number(look.line) * 1.17,
    ...(look.back === undefined ? {} : { backgroundColor: look.back }),
    ...sides(look.edges),
    ...(look.edges === undefined ? {} : { padding: '2px 4px' }),
  };
}

function Words({ piece }: { piece: Piece }) {
  if (piece.kind === 'break') return <br />;
  if (piece.kind === 'picture') {
    if (piece.url === undefined) return null;
    return (
      <img
        src={piece.url}
        alt={piece.alt}
        className="inline-block max-w-full align-bottom"
        style={{
          width: piece.width || undefined,
          aspectRatio: piece.width && piece.height ? `${piece.width} / ${piece.height}` : undefined,
        }}
      />
    );
  }
  if (piece.href === undefined) return <span style={runCss(piece.look)}>{piece.text}</span>;
  return (
    <a
      href={piece.href}
      title={piece.href}
      style={runCss(piece.look)}
      onClick={(e) => {
        e.preventDefault();
        openExternal(piece.href);
      }}
    >
      {piece.text}
    </a>
  );
}

function Para({ block, close }: { block: Paragraph; /** The next one is of the same kind and wants no gap. */ close: boolean }) {
  const { look, run, pieces, mark } = block;
  const css = paraCss(look);
  const inside: ReactNode = (
    <>
      {mark !== undefined && mark.text !== '' && (
        // The number stands in the room the line leaves in front.
        <span
          style={{
            ...runCss(mark.run),
            textDecoration: 'none',
            display: 'inline-block',
            minWidth: Math.max(0, -(look.first ?? 0)),
            textIndent: 0,
            paddingInlineEnd: 4,
          }}
        >
          {mark.text}
        </span>
      )}
      {pieces.map((piece, i) => (
        <Words key={i} piece={piece} />
      ))}
      {pieces.length === 0 && mark === undefined && '\u00a0'}
    </>
  );
  return createElement(
    look.level === undefined ? 'p' : `h${look.level}`,
    {
      style: {
        ...css,
        ...(close ? { marginBottom: 0 } : {}),
        fontSize: run.size,
        fontFamily: run.font ? face(run.font) : undefined,
        fontWeight: 'inherit',
        whiteSpace: 'pre-wrap',
        tabSize: 6,
      },
    },
    inside,
  );
}

function Grid({ table }: { table: Table }) {
  const total = table.widths.reduce((a, b) => a + b, 0);
  return (
    <table
      className="border-collapse"
      style={{
        width: total || undefined,
        maxWidth: '100%',
        tableLayout: total > 0 ? 'fixed' : 'auto',
        marginInline: table.align === 'center' ? 'auto' : table.align === 'right' ? 'auto 0' : `${Math.max(0, table.left)}px 0`,
      }}
    >
      {total > 0 && (
        <colgroup>
          {table.widths.map((width, i) => (
            <col key={i} style={{ width: `${(width / total) * 100}%` }} />
          ))}
        </colgroup>
      )}
      <tbody>
        {table.rows.map((row, r) => (
          <tr key={r}>
            {row.map(({ look, across, down, blocks }, c) => (
              <td
                key={c}
                colSpan={across}
                rowSpan={down}
                className="break-words"
                style={{
                  ...sides(look.edges),
                  backgroundColor: look.back,
                  verticalAlign: look.middle ?? 'top',
                  padding: `${look.pad?.top ?? 0} ${look.pad?.right ?? '7.2px'} ${look.pad?.bottom ?? 0} ${look.pad?.left ?? '7.2px'}`,
                }}
              >
                <Blocks blocks={blocks} />
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** Drawn once: zooming must not build a long document again. */
export const Blocks = memo(function Blocks({ blocks }: { blocks: readonly Block[] }) {
  return blocks.map((block, i) => {
    if (block.kind === 'table') return <Grid key={i} table={block} />;
    const next = blocks[i + 1];
    return (
      <Para
        key={i}
        block={block}
        close={block.look.close === true && next?.kind === 'paragraph' && next.look.close === true && next.look.list === block.look.list}
      />
    );
  });
});
