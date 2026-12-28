'use client';
// Butler's character, on the Appearance and the Voice page: one choice for the
// face and the voice.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { pickCharacter, useCallFace } from '@/shared/state/callFace';
import { Segmented } from '@/shared/ui/Segmented';
import { FieldRow } from '@/features/settings/presentation/primitives';

export function CharacterChoice({ onPicked }: { onPicked?: () => void }) {
  const s = t().settings.appearance.who;
  const who = useCallFace();
  const [problem, setProblem] = useState<string>();
  return (
    <>
      <FieldRow
        fit
        label={s.label}
        description={s.hint}
        control={
          <Segmented
            label={s.label}
            value={who}
            onChange={(next) => {
              void pickCharacter(next).then((why) => {
                setProblem(why);
                onPicked?.();
              });
            }}
            options={(['him', 'her'] as const).map((id) => ({ id, label: s.options[id] }))}
          />
        }
      />
      {problem !== undefined && (
        <p role="alert" className="pb-3 text-xs text-danger">
          {problem}
        </p>
      )}
    </>
  );
}
