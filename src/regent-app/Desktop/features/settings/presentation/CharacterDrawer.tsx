'use client';
// Draw your own character, in the picture's choices: a 14 x 14 grid painted with
// a body brush, a face brush and an eraser, shown live in the agent's colour
// and glass. Dragging paints; the keyboard moves a cursor (arrows) and
// paints (Space). Kept with the agent's other looks (shared/state/agentLooks).
import { Button } from '@/shared/ui/Button';
import { type KeyboardEvent, type PointerEvent, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Segmented } from '@/shared/ui/Segmented';
import { deleteDrawing, saveDrawing } from '@/shared/state/agentLooks';
import { AgentCharacter } from '@/shared/ui/shades/AgentCharacter';
import { BLANK, BOX, COLORS, paint, type Drawn, type Look } from '@/shared/ui/shades/characters';
import type { Grid } from '@/shared/ui/shades/shades';

type Tool = 'body' | 'face' | 'erase';
const INK = { body: '#', face: 'f', erase: '.' } as const;
const CELL = 14;

export function CharacterDrawer({ look, onPick, editing, initial, onDone }: {
  look: Look;
  /** `null`: back to none. */
  onPick: (look: Look | null) => void;
  /** The drawing being changed, or none for a new one. */
  editing?: Drawn;
  initial?: Grid;
  onDone: () => void;
}) {
  const s = t().settings.agents.look;
  const [grid, setGrid] = useState<Grid>(initial ?? BLANK);
  const [tool, setTool] = useState<Tool>('body');
  const [cursor, setCursor] = useState({ x: 6, y: 6 });
  const painting = useRef(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const blank = grid.every((row) => row === BLANK[0]);

  const at = (e: PointerEvent<HTMLDivElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    return { x: Math.floor(((e.clientX - r.left) / r.width) * BOX), y: Math.floor(((e.clientY - r.top) / r.height) * BOX) };
  };
  const stroke = (x: number, y: number) => setGrid((g) => paint(g, x, y, INK[tool]));
  const keys = (e: KeyboardEvent<HTMLDivElement>) => {
    const move = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (move !== undefined) {
      e.preventDefault();
      setCursor((c) => ({ x: Math.min(BOX - 1, Math.max(0, c.x + move[0])), y: Math.min(BOX - 1, Math.max(0, c.y + move[1])) }));
    } else if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      stroke(cursor.x, cursor.y);
    }
  };
  const done = () => {
    onPick({ ...look, shape: saveDrawing(grid, editing) });
    onDone();
  };

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between">
        <button type="button" onClick={onDone} className="text-xs text-text-secondary hover:text-text-primary">
          ‹ {s.back}
        </button>
        <p className="text-sm font-semibold text-text-primary">{s.drawTitle}</p>
        <span className="w-10" />
      </div>
      <p className="text-xs text-text-tertiary">{s.drawHint}</p>
      <div className="flex items-start gap-3">
        <div
          role="application"
          aria-label={s.canvas}
          tabIndex={0}
          onKeyDown={keys}
          onPointerDown={(e) => {
            painting.current = true;
            e.currentTarget.setPointerCapture(e.pointerId);
            const c = at(e);
            setCursor(c);
            stroke(c.x, c.y);
          }}
          onPointerMove={(e) => painting.current && stroke(at(e).x, at(e).y)}
          onPointerUp={() => (painting.current = false)}
          className="grid shrink-0 cursor-crosshair touch-none rounded-md border border-stroke-primary bg-[repeating-conic-gradient(var(--hover)_0_25%,var(--bg)_0_50%)] bg-[length:28px_28px]"
          style={{ gridTemplateColumns: `repeat(${BOX}, ${CELL}px)` }}
        >
          {grid.flatMap((row, y) =>
            [...row].map((c, x) => (
              <span
                key={`${x},${y}`}
                className={x === cursor.x && y === cursor.y ? 'outline outline-1 -outline-offset-1 outline-accent' : undefined}
                style={{ height: CELL, background: c === '#' ? COLORS[look.color] : c === 'f' ? '#111' : undefined }}
              />
            )),
          )}
        </div>
        <div className="flex flex-1 flex-col items-center gap-2 pt-2">
          <AgentCharacter look={look} drawing={grid} px={3} alive />
        </div>
      </div>
      <Segmented
        label={s.tools}
        value={tool}
        onChange={setTool}
        options={[
          { id: 'body', label: s.body },
          { id: 'face', label: s.faceTool },
          { id: 'erase', label: s.erase },
        ]}
      />
      <div className="flex items-center gap-2">
        <Button
          disabled={blank}
          onClick={done}
        >
          {s.save}
        </Button>
        <Button variant="ghost" onClick={() => setGrid(BLANK)}>
          {s.clear}
        </Button>
        {editing !== undefined && (
          <Button
            variant="ghost"
            className="ml-auto text-danger!"
            onClick={(e) => {
              if (e.detail > 1) return;
              // Agents wearing it go back to their own look: ask once first.
              if (!confirmDelete) return setConfirmDelete(true);
              if (look.shape === editing) onPick(null);
              void deleteDrawing(editing);
              onDone();
            }}
          >
            {confirmDelete ? t().settings.agents.deleteConfirm : s.delete}
          </Button>
        )}
      </div>
    </div>
  );
}
