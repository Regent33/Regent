export interface AgentDef {
  readonly name: string;
  readonly description: string;
  readonly system_prompt: string;
  readonly model: string | null;
  readonly tools: string | null;
  /** Takes notes in its tasks; missing (an older engine) means yes. */
  readonly learns?: boolean;
  /** Reads what Regent knows about you. */
  readonly reads_owner?: boolean;
  /** Notes it keeps, and those that wait for your yes. */
  readonly notes?: { readonly kept: number; readonly waiting: number };
}

export interface AgentEditor {
  readonly original: AgentDef | null;
  readonly draft: AgentDef | null;
}

export const EMPTY_AGENT: AgentDef = { name: '', description: '', system_prompt: '', model: '', tools: '' };

export const normalizeAgent = (a: AgentDef): AgentDef => ({
  name: a.name, description: a.description, system_prompt: a.system_prompt,
  model: a.model ?? '', tools: a.tools ?? '',
});

export function currentDraft(editor: AgentEditor, agents: readonly AgentDef[]) {
  const { original, draft } = editor;
  const latest = agents.find((a) => a.name === original?.name);
  const dirty = JSON.stringify(draft) !== JSON.stringify(original);
  const changed = original !== null && JSON.stringify(latest === undefined ? null : normalizeAgent(latest)) !== JSON.stringify(original);
  return {
    draft: original === null || dirty ? draft : latest === undefined ? null : normalizeAgent(latest),
    conflict: dirty && changed,
  };
}

export function changeDraft(editor: AgentEditor, agents: readonly AgentDef[], patch: Partial<AgentDef>): AgentEditor {
  const { draft } = currentDraft(editor, agents);
  if (draft === null) return editor;
  const dirty = JSON.stringify(editor.draft) !== JSON.stringify(editor.original);
  const latest = agents.find((a) => a.name === editor.original?.name);
  const original = !dirty && latest !== undefined ? normalizeAgent(latest) : editor.original;
  return { original, draft: { ...draft, ...patch } };
}

export function completeSave(editor: AgentEditor, saved: AgentDef): AgentEditor {
  const name = editor.original?.name ?? editor.draft?.name;
  if (name !== saved.name || editor.draft === null) return editor;
  return { original: normalizeAgent(saved), draft: editor.draft };
}

export function completeRemoval(editor: AgentEditor, name: string): AgentEditor {
  return editor.original?.name === name ? { original: null, draft: null } : editor;
}
