'use client';
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { type AgentDef, type AgentEditor, EMPTY_AGENT, changeDraft, completeRemoval, completeSave, currentDraft, normalizeAgent } from '../domain/agentEditor';

/** A new one that isn't saved yet: it waits for another "New agent". */
let begun: AgentDef | undefined;

export function useAgentEditor(agents: readonly AgentDef[]) {
  const [editor, setEditor] = useState<AgentEditor>({ original: null, draft: null });
  const [confirmDelete, setConfirmDelete] = useState(false);
  const { draft, conflict } = currentDraft(editor, agents);
  const selected = editor.original?.name ?? null;
  const creating = draft !== null && selected === null;
  if (creating) begun = draft;
  const open = (a: AgentDef) => {
    const normalized = normalizeAgent(a);
    setEditor({ original: normalized, draft: normalized });
    setConfirmDelete(false);
  };
  return {
    selected, draft, confirmDelete, creating,
    error: conflict ? t().settings.agents.conflict : undefined,
    valid: !conflict && draft !== null && draft.name.trim() !== '' && draft.description.trim() !== '',
    open,
    openNew: () => { setEditor({ original: null, draft: begun ?? { ...EMPTY_AGENT } }); setConfirmDelete(false); },
    set: (patch: Partial<AgentDef>) => setEditor((current) => changeDraft(current, agents, patch)),
    close: () => { setEditor({ original: null, draft: null }); setConfirmDelete(false); },
    requestDelete: () => setConfirmDelete(true),
    saved: (agent: AgentDef) => { begun = undefined; setEditor((current) => completeSave(current, agent)); },
    removed: (name: string) => { setEditor((current) => completeRemoval(current, name)); setConfirmDelete(false); },
  };
}
