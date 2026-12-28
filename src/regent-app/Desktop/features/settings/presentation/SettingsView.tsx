'use client';
// Settings: its menu stands on the glass of the pop-up, the page on paper beside
// it. The search finds a page by its name or by the controls inside it
// (sections.tsx); Enter opens the first hit.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { ListRow } from '@/shared/ui/ListRow';
import { Pane } from '@/shared/ui/Overlay';
import { RailGlide } from '@/shared/ui/RailGlide';
import { SearchField } from '@/shared/ui/SearchField';
import { askedPage } from '@/shared/state/overlays';
import { type SectionId, findPages, GROUPS, labelsOf } from '@/features/settings/presentation/sections';

export function SettingsView() {
  const s = t().settings;
  const [section, setSection] = useState<SectionId>(
    () => {
      // The models on this computer sit at the end of the keys page.
      const asked = askedPage() === 'localModels' ? 'apiKeys' : askedPage();
      return GROUPS.flat().find((page) => page.id === asked)?.id ?? 'appearance';
    },
  );
  const [query, setQuery] = useState('');
  const groups = findPages(query, (id) => s.sections[id], (id) => labelsOf((s as Record<string, unknown>)[id]));
  const open = GROUPS.flat().find((page) => page.id === section);

  return (
    <div className="grid min-h-0 grid-cols-[206px_minmax(0,1fr)]">
      <nav aria-label={t().pages.settings} className="flex min-h-0 flex-col px-2 pt-4.25">
        <h2 className="px-2.25 text-[17px] font-[620] tracking-[-0.01em] text-text-primary">{t().pages.settings}</h2>
        <SearchField
          className="mt-3 shrink-0"
          label={s.searchLabel}
          placeholder={s.searchPlaceholder}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && groups.length > 0) setSection(groups[0][0].id);
          }}
        />
        <div className="relative mt-3 soft-ends [--soft-bar:0px] flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto pb-3 [scrollbar-width:none]">
          <RailGlide on={`${section} ${query}`} radius="rounded-md" className="bg-sel shadow-[inset_0_1px_0_var(--edge)]" />
          {groups.map((group) => (
            <div key={group[0].id} className="flex flex-col gap-px [&>button]:relative [&>button]:min-h-0 [&>button]:h-7.5 [&>button[aria-current]]:bg-transparent [&>button[aria-current]]:shadow-none">
              {group.map(({ id, Icon }) => (
                <ListRow
                  key={id}
                  icon={<Icon className="size-4.25" />}
                  label={s.sections[id]}
                  active={section === id}
                  aria-current={section === id ? 'page' : undefined}
                  onClick={() => setSection(id)}
                />
              ))}
            </div>
          ))}
          {groups.length === 0 && <p className="px-2.25 text-[13px] text-text-tertiary">{s.searchEmpty}</p>}
        </div>
      </nav>
      <Pane className="my-2 mr-2">
        {/* Each page arrives like one (pop-page, app/popups.css). */}
        <div key={section} className="pop-page soft-ends h-full overflow-y-auto">
          {open?.view(setSection)}
        </div>
      </Pane>
    </div>
  );
}
