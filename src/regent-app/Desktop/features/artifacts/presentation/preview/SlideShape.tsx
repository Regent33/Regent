'use client';
// One thing on a slide: a shape with its words, a picture, a table or a chart.
import type { CSSProperties } from 'react';
import { openExternal } from '@/shared/infrastructure/opener';
import type { Body, Line } from '../../domain/office/slideText';
import type { Shape } from '../../domain/office/slideShapes';
import { ChartView } from './ChartView';

function Words({ line }: { line: Line }) {
  return (
    <p className="relative m-0" style={{ ...line.css, minHeight: line.size * 1.2, fontSize: line.size }}>
      {line.mark !== undefined && (
        <span style={{ ...line.mark.css, display: 'inline-block', minWidth: line.mark.room, textIndent: 0 }}>
          {line.mark.text}
          {line.mark.room === 0 && '\u00a0'}
        </span>
      )}
      {line.runs.map((run, i) => {
        const css = run.css as CSSProperties;
        const { href } = run;
        if (href === undefined)
          return (
            <span key={i} style={css}>
              {run.text}
            </span>
          );
        return (
          <a
            key={i}
            href={href}
            title={href}
            style={{ ...css, textDecoration: 'underline' }}
            onClick={(e) => {
              e.preventDefault();
              openExternal(href);
            }}
          >
            {run.text}
          </a>
        );
      })}
    </p>
  );
}

export function SlideWords({ body, across = false }: { body: Body; /** In a table's cell, which places it itself. */ across?: boolean }) {
  const words = body.lines.map((line, i) => <Words key={i} line={line} />);
  if (across) return words;
  const turned: CSSProperties =
    body.turned === undefined ? {} : { writingMode: 'vertical-rl', ...(body.turned === 'vert270' ? { rotate: '180deg' } : {}) };
  return (
    <div className="absolute inset-0 flex flex-col" style={{ ...(body.css as CSSProperties), justifyContent: body.stands, ...turned }}>
      <div className="w-full shrink-0">{words}</div>
    </div>
  );
}

/** Behind the words: the outline, filled and drawn. */
function Outline({
  shape: {
    place: { w, h, flipX, flipY },
    form,
    fill,
    stroke,
  },
}: {
  shape: Shape;
}) {
  const flip = flipX || flipY ? { transform: `scale(${flipX ? -1 : 1}, ${flipY ? -1 : 1})` } : {};
  if (form.kind !== 'path') {
    const border = stroke === undefined ? {} : { border: `${stroke.width}px ${stroke.dashed ? 'dashed' : 'solid'} ${stroke.color}` };
    return (
      <div
        className="absolute inset-0"
        style={{ background: fill, borderRadius: form.kind === 'oval' ? '50%' : form.radius, ...border, ...flip }}
      />
    );
  }
  // A blend can't fill a drawn outline as CSS says it, so the outline cuts it instead.
  const blend = fill !== undefined && !fill.startsWith('#');
  const end = (id: 'start' | 'end') => {
    if (!stroke?.[id]) return null;
    const [x, y, turn] = [id === 'end' ? w : 0, id === 'end' ? h : 0, (Math.atan2(h, w) * 180) / Math.PI + (id === 'end' ? 0 : 180)];
    return (
      <path
        fill={stroke.color}
        d="M0 0L-9 -4.5V4.5Z"
        transform={`translate(${x} ${y}) rotate(${turn}) scale(${Math.max(1, stroke.width / 2)})`}
      />
    );
  };
  return (
    <>
      {blend && <div className="absolute inset-0" style={{ background: fill, clipPath: `path("${form.d}")`, ...flip }} />}
      <svg aria-hidden className="absolute inset-0 overflow-visible" width={Math.max(w, 1)} height={Math.max(h, 1)} style={flip}>
        <path
          d={form.d}
          fill={blend || fill === undefined ? 'none' : fill}
          stroke={stroke?.color}
          strokeWidth={stroke?.width}
          strokeDasharray={stroke?.dashed ? `${stroke.width * 4} ${stroke.width * 3}` : undefined}
        />
        {end('start')}
        {end('end')}
      </svg>
    </>
  );
}

function Picture({ shape: { picture, alt, form, place } }: { shape: Shape }) {
  const [l, t, r, b] = picture!.crop as [number, number, number, number];
  const [wide, high] = [1 / Math.max(0.01, 1 - l - r), 1 / Math.max(0.01, 1 - t - b)];
  return (
    <div
      className="absolute inset-0 overflow-hidden"
      style={{
        borderRadius: form.kind === 'oval' ? '50%' : form.kind === 'box' ? form.radius : 0,
        ...(form.kind === 'path' ? { clipPath: `path("${form.d}")` } : {}),
        opacity: picture!.alpha,
      }}
    >
      <img
        src={picture!.url}
        alt={alt}
        draggable={false}
        className="absolute max-w-none"
        style={{ width: place.w * wide, height: place.h * high, left: -l * wide * place.w, top: -t * high * place.h }}
      />
    </div>
  );
}

export function SlideShape({ shape }: { shape: Shape }) {
  const { x, y, w, h, turn } = shape.place;
  return (
    <div className="absolute" style={{ left: x, top: y, width: w, height: h, ...(turn === 0 ? {} : { rotate: `${turn}deg` }) }}>
      {(shape.fill !== undefined || shape.stroke !== undefined) && <Outline shape={shape} />}
      {shape.picture !== undefined && <Picture shape={shape} />}
      {shape.chart !== undefined && <ChartView chart={shape.chart} width={w} height={h} />}
      {shape.table !== undefined && (
        <table className="w-full table-fixed border-collapse">
          <colgroup>
            {shape.table.widths.map((width, i) => (
              <col key={i} style={{ width }} />
            ))}
          </colgroup>
          <tbody>
            {shape.table.rows.map((row, r) => (
              <tr key={r} style={{ height: row.height }}>
                {row.cells.map((cell, c) => (
                  <td key={c} colSpan={cell.across} rowSpan={cell.down} style={cell.css as CSSProperties}>
                    {cell.body !== undefined && <SlideWords body={cell.body} across />}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {shape.body !== undefined && <SlideWords body={shape.body} />}
    </div>
  );
}
