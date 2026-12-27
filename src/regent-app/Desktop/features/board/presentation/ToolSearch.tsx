'use client';
// Every single tool of an agent, found by typing: what the groups above don't
// split. The list opens with the first letter, or with "all tools".
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { SearchField } from '@/shared/ui/SearchField';
import { findTools, firstSentence, hasTool, toggled, toolLabel } from '../domain/tools';
import { useAgentTools } from '../viewmodels/useAgentTools';

export function ToolSearch({ tools, onChange }: { tools: string | null; onChange: (tools: string) => void }) {
  const s = t().board.agents;
  const all = useAgentTools();
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState(false);
  if (all.length === 0) return null;
  const typed = query.trim() !== '';
  const shown = findTools(all, query);
  return (
    <div className="mt-2.5">
      <SearchField
        label={s.searchTools}
        placeholder={s.searchTools}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        // Enter would save the agent; here it takes the first hit.
        onKeyDown={(e) => {
          if (e.key !== 'Enter') return;
          e.preventDefault();
          const hit = typed ? shown[0] : undefined;
          if (hit) onChange(toggled(tools, [hit.name], !hasTool(tools, hit.name)));
        }}
      />
      {!typed && (
        <button
          type="button"
          aria-expanded={open}
          className="mt-1.5 cursor-pointer text-xs text-text-secondary underline-offset-2 hover:text-text-primary hover:underline"
          onClick={() => setOpen(!open)}
        >
          {open ? s.hideTools : s.showTools(all.length)}
        </button>
      )}
      {(open || typed) && (
        <ul aria-label={s.searchTools} className="mt-1.5 max-h-56 overflow-y-auto rounded-md bg-well p-1">
          {shown.length === 0 && <li className="px-2 py-1.5 text-xs text-text-secondary">{s.noTool}</li>}
          {shown.map((tool) => (
            <li key={tool.name}>
              <label className="flex cursor-pointer items-start gap-2.5 rounded-[7px] px-2 py-1.5 hover:bg-hover">
                <input
                  type="checkbox"
                  className="mt-0.5 size-4 shrink-0 cursor-pointer accent-(--accent)"
                  checked={hasTool(tools, tool.name)}
                  onChange={(e) => onChange(toggled(tools, [tool.name], e.target.checked))}
                />
                <span className="min-w-0">
                  <span className="block text-[13px] font-[530] text-text-primary">{toolLabel(tool.name)}</span>
                  <span className="line-clamp-2 text-xs text-text-secondary">{tool.off ? s.toolOff : firstSentence(tool.about)}</span>
                </span>
              </label>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
