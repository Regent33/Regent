'use client';
// How Regent looks on this computer. Every choice holds at once, no Apply: the
// theme (shared/state/theme) and the rest (shared/state/appearance).
import type { ReactNode } from 'react';
import { LANGUAGES } from '@/shared/i18n/languages';
import { pickedLanguage, pickLanguage, t } from '@/shared/i18n/t';
import { type Appearance, setAppearance, useAppearance } from '@/shared/state/appearance';
import { useCallFace } from '@/shared/state/callFace';
import { useCanGlass } from '@/shared/state/glass';
import { useTheme } from '@/shared/state/theme';
import { Bust } from '@/shared/ui/dots/Bust';
import { Segmented } from '@/shared/ui/Segmented';
import { Switch } from '@/shared/ui/Switch';
import { RegentPicture } from '@/features/shell/presentation/RegentPicture';
import { CharacterChoice } from '@/features/settings/presentation/CharacterChoice';
import { FieldRow, Section, SelectField } from '@/features/settings/presentation/primitives';

const THEMES = ['light', 'dark', 'system'] as const;
const CALLS = ['face', 'voice'] as const;

/** Choices you see before you pick one: a small picture of each. */
function Looks<T extends string>({ name, label, hint, ids, words, value, onPick, inside }: {
  name: string;
  label: string;
  hint?: string;
  ids: readonly T[];
  words: Record<T, string>;
  value: T;
  onPick: (id: T) => void;
  inside?: (id: T) => ReactNode;
}) {
  return (
    <fieldset className="pb-3">
      <legend className="text-sm font-[580] text-text-primary">{label}</legend>
      {hint !== undefined && <p className="mt-0.5 text-[13px] text-text-secondary">{hint}</p>}
      <div className="mt-2.75 grid gap-3.5" style={{ gridTemplateColumns: `repeat(${ids.length}, 1fr)` }}>
        {ids.map((id) => (
          <label key={id} className="cursor-pointer text-center text-[13px] font-[530] text-text-primary">
            <input type="radio" name={name} className="peer sr-only" checked={value === id} onChange={() => onPick(id)} />
            <span aria-hidden data-look={id} className="look mb-2 block h-23 overflow-hidden rounded-[10px]">
              {inside?.(id)}
            </span>
            {words[id]}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

function Choice<K extends 'picture' | 'dots'>({
  name,
  words,
  icon,
}: {
  name: K;
  words: { label: string; hint: string; options: Record<Appearance[K], string> };
  icon?: (id: Appearance[K]) => ReactNode;
}) {
  const value = useAppearance(name);
  const ids = Object.keys(words.options) as Appearance[K][];
  return (
    <FieldRow
      fit
      label={words.label}
      description={words.hint}
      control={
        <Segmented
          label={words.label}
          value={value}
          onChange={(id) => setAppearance({ [name]: id })}
          options={ids.map((id) => ({ id, label: words.options[id], icon: icon?.(id) }))}
        />
      }
    />
  );
}

function OnOff({ name, words }: { name: 'glass' | 'foldOnCalls' | 'newChats'; words: { label: string; hint: string } }) {
  const on = useAppearance(name);
  return (
    <FieldRow
      fit
      label={words.label}
      description={words.hint}
      control={<Switch label={words.label} checked={on} onChange={(next) => setAppearance({ [name]: next })} />}
    />
  );
}

export function AppearanceSection() {
  const s = t().settings.appearance;
  const { mode, setMode } = useTheme();
  const canGlass = useCanGlass();
  const call = useAppearance('call');
  const who = useCallFace();
  const name = s.who.options[who];

  return (
    <Section title={s.title} description={s.description}>
      <FieldRow
        label={s.language.label}
        description={s.language.hint}
        control={
          <SelectField
            label={s.language.label}
            value={pickedLanguage()}
            onChange={pickLanguage}
            options={[
              { value: 'system', label: s.language.system },
              ...LANGUAGES.map((l) => ({ value: l.id, label: l.name })),
            ]}
          />
        }
      />
      <Looks name="theme" label={s.themeLabel} ids={THEMES} words={s.themes} value={mode} onPick={setMode} />
      <Looks
        name="call"
        label={s.call.label}
        hint={s.call.hint}
        ids={CALLS}
        words={{ ...s.call.options, face: s.call.options.face(name) }}
        value={call}
        onPick={(id) => setAppearance({ call: id })}
        inside={(id) => id === 'face' && <Bust onPaper who={who} className="absolute -z-10 -top-10.5 left-1/2 w-55 -translate-x-1/2 bg-surface [mask:linear-gradient(90deg,transparent,#000_18%_82%,transparent)]" />}
      />
      <CharacterChoice />
      {canGlass && <OnOff name="glass" words={s.glass} />}
      <Choice name="picture" words={s.picture} icon={(id) => <RegentPicture show={id} small />} />
      <OnOff name="foldOnCalls" words={s.foldOnCalls} />
      <OnOff name="newChats" words={{ ...s.newChats, label: s.newChats.label(name) }} />
      <Choice name="dots" words={s.dots} />
    </Section>
  );
}
