'use client';
// Makes a profile, or changes one: its picture and its name, and the way out.
// How it behaves and what it knows about you are on the page itself.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { Overlay } from '@/shared/ui/Overlay';
import { MAIN } from '@/shared/ui/shades/NamedPicture';
import { useEscape } from '@/shared/ui/useEscape';
import { AgentLookPicker } from '@/features/settings/presentation/AgentLookPicker';
import { CONTROL, Labeled } from '@/features/settings/presentation/primitives';
import { useProfileForm } from '@/features/profiles/viewmodels/useProfileForm';
import type { ProfilesState } from '@/features/profiles/viewmodels/useProfiles';
import { nameOf } from './ProfileCard';

export function ProfileDialog({ name, vm, onClose }: { name: string | undefined; vm: ProfilesState; onClose: () => void }) {
  const s = t().profiles;
  const form = useProfileForm(name, vm, onClose);
  const [asking, setAsking] = useState(false);
  useEscape(onClose, !asking);
  const title = name === undefined ? s.newProfile : s.edit(nameOf(name));
  const main = name === MAIN;
  return (
    <Overlay small label={title} closeLabel={s.cancel} onClose={onClose}>
      <form
        className="flex min-h-0 flex-col gap-4 overflow-y-auto px-7 pt-5.5 pb-6"
        onSubmit={(e) => {
          e.preventDefault();
          if (form.ready) void form.save();
        }}
      >
        <h2 className="max-w-full truncate pr-10 text-2xl font-[640] tracking-[-0.022em]">{title}</h2>
        <AgentLookPicker owner="profile" name={name ?? form.wanted} picture={form.picture} />
        <Labeled label={s.nameLabel} hint={main ? s.nameMain : s.nameHint}>
          <input
            data-autofocus={name === undefined || undefined}
            className={`${CONTROL} disabled:opacity-60`}
            maxLength={32}
            spellCheck={false}
            disabled={main}
            value={main ? nameOf(MAIN) : form.typed}
            onChange={(e) => form.setTyped(e.target.value)}
          />
        </Labeled>
        {form.problem !== undefined && (
          <p role="alert" className="text-[13px] text-danger">
            {form.problem}
          </p>
        )}
        <div className="flex items-center gap-2">
          <Button type="submit" disabled={!form.ready}>
            {name === undefined ? s.create : s.save}
          </Button>
          <Button variant="ghost" onClick={onClose}>
            {s.cancel}
          </Button>
          {name !== undefined && !main && (
            <Button variant="ghost" className="ml-auto text-danger!" disabled={form.busy} onClick={() => setAsking(true)}>
              {s.delete}
            </Button>
          )}
        </div>
      </form>
      {asking && (
        <ConfirmDialog
          title={s.deleteTitle(nameOf(name ?? ''))}
          description={s.deleteAbout}
          confirmLabel={s.delete}
          cancelLabel={s.cancel}
          onCancel={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            void form.remove();
          }}
        />
      )}
    </Overlay>
  );
}
