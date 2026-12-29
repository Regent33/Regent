'use client';
// Everything an agent has (name, picture, what it is for, instructions, model,
// tools), as a form. The name is who it is on the board, so it stays once saved.
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CONTROL, Labeled } from '@/features/settings/presentation/primitives';
import { ModelInput } from './ModelInput';
import { ToolPicker } from './ToolPicker';
import { AgentLookPicker } from '@/features/settings/presentation/AgentLookPicker';
import type { AgentDef, AgentsState } from '../viewmodels/useAgents';
import type { useAgentEditor } from '../viewmodels/useAgentEditor';
import { usePictureDraft } from '@/features/settings/viewmodels/usePictureDraft';
import { personName } from '@/shared/ui/personName';

export function AgentForm({ vm, editor, draft, onDone }: {
  vm: AgentsState;
  editor: ReturnType<typeof useAgentEditor>;
  draft: AgentDef;
  /** Saved or deleted: a pop-up closes. */
  onDone?: () => void;
}) {
  const s = t().settings.agents;
  const { confirmDelete, creating, valid, set } = editor;
  const picture = usePictureDraft('agent', creating ? undefined : draft.name);
  const [problem, setProblem] = useState<string>();
  useEffect(() => setProblem(undefined), [draft.name]);

  const save = async () => {
    if (!(await vm.save(draft))) return;
    const wrong = await picture.commit(draft.name);
    editor.saved(draft);
    setProblem(wrong);
    if (wrong === undefined) onDone?.();
  };
  const remove = async () => {
    if (!confirmDelete) return editor.requestDelete();
    if (!(await vm.remove(draft.name))) return;
    editor.removed(draft.name);
    onDone?.();
  };

  return (
    <form
      className="min-w-0 flex-1 space-y-3.5"
      onSubmit={(e) => {
        e.preventDefault();
        void save();
      }}
    >
      <AgentLookPicker owner="agent" name={draft.name} picture={picture} />
      <Labeled label={s.nameLabel} hint={creating ? s.nameHint : s.nameLockedHint}>
        <input
          data-autofocus={creating || undefined}
          className={`${CONTROL} disabled:opacity-60`}
          value={creating ? draft.name.replaceAll('-', ' ') : personName(draft.name)}
          disabled={!creating}
          // Kept as one word, so a message can say @receipt-sorter.
          onChange={(e) => set({ name: e.target.value.trimStart().replace(/\s+/g, '-') })}
        />
      </Labeled>
      <Labeled label={s.descriptionLabel} hint={s.descriptionHint}>
        <input className={CONTROL} value={draft.description} onChange={(e) => set({ description: e.target.value })} />
      </Labeled>
      <Labeled label={s.promptLabel} hint={s.promptHint}>
        <textarea
          className={`${CONTROL} min-h-24 font-mono text-xs`}
          value={draft.system_prompt}
          onChange={(e) => set({ system_prompt: e.target.value })}
        />
      </Labeled>
      <Labeled label={s.modelLabel} hint={s.modelHint}>
        <ModelInput value={draft.model ?? ''} label={s.modelLabel} same={s.modelSame} onChange={(model) => set({ model })} />
      </Labeled>
      <ToolPicker tools={draft.tools} onChange={(tools) => set({ tools })} />
      {(problem ?? vm.error) !== undefined && (
        <p role="alert" className="text-xs text-danger">
          {problem ?? vm.error}
        </p>
      )}
      <div className="flex items-center gap-2 pt-1">
        <Button type="submit" disabled={!valid || vm.saving}>
          {vm.saving ? s.saving : s.save}
        </Button>
        {!creating && (
          <Button variant="ghost" className="ml-auto text-danger!" disabled={vm.saving || editor.error !== undefined} onClick={(e) => { if (e.detail < 2) void remove(); }}>
            {confirmDelete ? s.deleteConfirm : s.delete}
          </Button>
        )}
      </div>
    </form>
  );
}
