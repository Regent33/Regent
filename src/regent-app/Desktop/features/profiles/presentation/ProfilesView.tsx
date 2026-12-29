'use client';
// Profiles: every one as a card, with what they share under the cards; a line that
// leads to the agents, who take tasks; and then how the profile you talk to now behaves and what it
// knows about you. A switch loads (and saves) the other one's own texts.
import { t } from '@/shared/i18n/t';
import { displayModel } from '@/shared/ui/displayModel';
import { ErrorState } from '@/shared/ui/ErrorState';
import { PageFrame, PageHead } from '@/shared/ui/PageFrame';
import { useProfileMeta } from '@/features/profiles/viewmodels/useProfileMeta';
import { useProfiles } from '@/features/profiles/viewmodels/useProfiles';
import { AgentsLink } from './AgentsLink';
import { nameOf } from './ProfileCard';
import { ProfileDeck } from './ProfileDeck';
import { PersonaField } from './PersonaField';

const FACETS = ['identity', 'preferences', 'habits', 'constraints', 'goals'] as const;

export function ProfilesView() {
  const s = t().profiles;
  const meta = useProfileMeta();
  const vm = useProfiles();
  return (
    <PageFrame title={s.title} about={s.about}>
      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      <ProfileDeck vm={vm} />
      <p className="on-paper mt-3 max-w-[78ch] text-[13px] text-pretty text-text-secondary">{s.shared(meta.model && displayModel(meta.model), meta.skillCount)}</p>
      <AgentsLink />
      <div key={vm.turn}>
        <PageHead title={s.soulTitle(nameOf(vm.active))} about={s.soulAbout} />
        <PersonaField tall profile={vm.active} label={s.soulLabel} placeholder={s.soulPlaceholder} />
        <PageHead title={s.you.title} about={s.you.about} />
        <div className="grid grid-cols-2 gap-x-4 gap-y-3">
          {FACETS.map((facet) => (
            <div key={facet} className="last:odd:col-span-2">
              <PersonaField profile={vm.active} of={`about.${facet}`} label={s.you.facets[facet]} placeholder={s.you.examples[facet]} />
            </div>
          ))}
        </div>
      </div>
    </PageFrame>
  );
}
