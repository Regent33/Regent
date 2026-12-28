'use client';
// What an agent may use, in groups people know. None picked: all of them.
import { t } from '@/shared/i18n/t';
import { GROUPS, TOOL_GROUPS, hasGroup, others, toggled, toolLabel } from '../domain/tools';
import { ToolSearch } from './ToolSearch';

const CHIP = 'h-8 cursor-pointer rounded-md px-3 text-[13px] font-[530] transition-[background-color,color,scale] duration-150 active:scale-[0.97]';

export function ToolPicker({ tools, onChange }: { tools: string | null; onChange: (tools: string) => void }) {
  const s = t();
  const chip = (id: string, label: string, names: readonly string[], on: boolean) => (
    <button
      key={id}
      type="button"
      aria-pressed={on}
      className={`${CHIP} ${on ? 'bg-jet text-on-jet' : 'text-text-secondary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] hover:bg-hover hover:text-text-primary'}`}
      onClick={() => onChange(toggled(tools, names, !on))}
    >
      {label}
    </button>
  );
  return (
    <fieldset>
      <legend className="text-sm font-medium text-text-primary">
        {s.settings.agents.toolsLabel}
        <span className="ml-2 text-xs font-normal text-text-secondary">{(tools ?? '').trim() === '' ? s.board.agents.allTools : s.board.agents.onlyThese}</span>
      </legend>
      <div className="mt-2 flex flex-wrap gap-1.5">
        {GROUPS.map((group) => chip(group, s.board.agents.groups[group], TOOL_GROUPS[group], hasGroup(tools, group)))}
        {others(tools).map((name) => chip(name, toolLabel(name), [name], true))}
      </div>
      <ToolSearch tools={tools} onChange={onChange} />
    </fieldset>
  );
}
