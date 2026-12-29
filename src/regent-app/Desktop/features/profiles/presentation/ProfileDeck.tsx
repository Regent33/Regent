'use client';
// The profiles as cards: the one you talk to now stands tall at the left, a press
// on another switches to it, and the last card makes a new one.
import { useState } from 'react';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { t } from '@/shared/i18n/t';
import { AddIcon } from '@/shared/ui/iconsPages';
import type { ProfilesState } from '@/features/profiles/viewmodels/useProfiles';
import { lastCard } from '../domain/deck';
import { ProfileCard } from './ProfileCard';
import { ProfileDialog } from './ProfileDialog';

/** One row, or two and the gap between them. */
const LOW = 'h-[216px]';
const TALL = 'row-span-2 h-[444px]';

export function ProfileDeck({ vm }: { vm: ProfilesState }) {
  const s = t().profiles;
  const router = useRouter();
  /** Whose form is open: a profile's, or a new one's (`undefined`). */
  const [form, setForm] = useState<{ name: string | undefined }>();
  const others = vm.profiles.filter((name) => name !== vm.active);
  const [columns, rows] = lastCard(others.length + 1);
  return (
    <>
      <ul className="grid grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)_minmax(0,1fr)] gap-3">
        {[vm.active, ...others].map((name) => (
          <li key={name} className={name === vm.active || others.length === 1 ? TALL : LOW}>
            <ProfileCard
              name={name}
              active={name === vm.active}
              onPress={() => (name === vm.active ? router.push('/') : void vm.switchTo(name))}
              onEdit={() => setForm({ name })}
            />
          </li>
        ))}
        {/* With a row to itself it needs no more height than a button. */}
        <li className={rows === 2 ? TALL : columns === 3 ? 'h-24' : LOW} style={{ gridColumn: `span ${columns}` }}>
          <button
            type="button"
            className="flex size-full cursor-pointer flex-col items-center justify-center gap-1.75 rounded-xl bg-paper text-text-secondary shadow-[inset_0_0_0_1.5px_var(--stroke-secondary)] hover:bg-hover hover:text-text-primary"
            onClick={() => setForm({ name: undefined })}
          >
            <AddIcon className="size-5" />
            <b className="text-sm font-[620]">{s.newProfile}</b>
          </button>
        </li>
      </ul>
      {form !== undefined && <ProfileDialog name={form.name} vm={vm} onClose={() => setForm(undefined)} />}
    </>
  );
}
