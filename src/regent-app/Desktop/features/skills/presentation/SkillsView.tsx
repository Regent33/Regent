'use client';
// Skills, tools and connectors: the one place to browse what Regent can use.
// One search over all three; each tab counts its own matches. Connectors are the
// Settings panel itself (McpPanel). The other two: category chips, then the
// matches by category, a switch on every row.
//
// Skills carry no category of their own: the first of their tags stands in.
// Tools have a real (optional) `toolset`. Groups are made in domain/groups.
import { useMemo, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { plainName, toolName } from '@/shared/ui/toolName';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Pane } from '@/shared/ui/Overlay';
import { SearchField } from '@/shared/ui/SearchField';
import { Segmented } from '@/shared/ui/Segmented';
import { found, grouping, inOrder, isCoding, TOOL_GROUPS, toolGroupOf } from '@/features/skills/domain/groups';
import { useSkillsList } from '@/features/skills/viewmodels/useSkillsList';
import { useToolsList } from '@/features/skills/viewmodels/useToolsList';
import { countConnectors } from '@/features/settings/domain/connectorCatalog';
import { McpPanel } from '@/features/settings/presentation/McpSection';
import { useMcp } from '@/features/settings/viewmodels/useMcp';
import { CategoryChips } from '@/features/skills/presentation/CategoryChips';
import { GroupedRows, type GroupedItem } from '@/features/skills/presentation/GroupedRows';
import { RowToggle } from '@/features/skills/presentation/RowToggle';

type Tab = 'skills' | 'toolsets' | 'connectors';

/** A skill as a person reads it: our words for the ones he comes with, its own
 *  for the others. */
function shownAs(skill: { readonly name: string; readonly description?: string }) {
  const names = t().skills.names;
  const known = Object.hasOwn(names, skill.name) ? names[skill.name as keyof typeof names] : undefined;
  return { name: known?.name ?? plainName(skill.name), does: known?.does ?? skill.description };
}

/** A tool the same way. One we have no words for (a connector's) has its name. */
function toolShownAs({ name }: { readonly name: string }) {
  const about = t().skills.toolAbout;
  return { name: toolName(name), does: Object.hasOwn(about, name) ? about[name as keyof typeof about] : undefined };
}

function matches(query: string, name: string, description?: string): boolean {
  return found(`${name} ${plainName(name)} ${description ?? ''}`, query);
}

const sum = (counts: ReadonlyMap<string, number>) => [...counts.values()].reduce((n, x) => n + x, 0);

export function SkillsView() {
  const s = t().skills;
  const skills = useSkillsList();
  const tools = useToolsList();
  const connectors = useMcp();
  const [tab, setTab] = useState<Tab>('skills');
  const [query, setQuery] = useState('');
  const [chip, setChip] = useState<string>();

  // Skills: chips are the CATEGORIES (first tag — same rule as the section
  // headings below), not one chip per free-form tag. Per-tag chips exploded
  // into 40+ single-count pills the moment the bundled library grew.
  const skillGroup = useMemo(
    () => {
      const named = grouping(skills.skills.map((skill) => skill.tags[0]), s.groupEveryday);
      return ({ name, tags: [tag] }: { readonly name: string; readonly tags: readonly string[] }) =>
        isCoding(tag) ? s.groupCoding : Object.hasOwn(s.names, name) ? s.groupEveryday : named(tag);
    },
    [skills.skills, s],
  );
  const skillChipCounts = useMemo(() => {
    const counts = new Map<string, number>();
    for (const skill of skills.skills) {
      const category = skillGroup(skill);
      counts.set(category, (counts.get(category) ?? 0) + (matches(query, `${skill.name} ${shownAs(skill).name}`, `${shownAs(skill).does} ${skill.description}`) ? 1 : 0));
    }
    return counts;
  }, [skills.skills, query, skillGroup]);

  const skillItems: GroupedItem[] = useMemo(
    () =>
      skills.skills
        .filter(
          (skill) =>
            matches(query, `${skill.name} ${shownAs(skill).name}`, `${shownAs(skill).does} ${skill.description}`) &&
            (chip === undefined || skillGroup(skill) === chip),
        )
        .map((skill) => ({
          key: skill.name,
          name: shownAs(skill).name,
          description: shownAs(skill).does,
          category: skillGroup(skill),
          dimmed: skill.archived,
          toggle: (
            <RowToggle
              checked={!skill.archived}
              onToggle={(on) => skills.setEnabled(skill.name, on)}
              label={shownAs(skill).name}
            />
          ),
        })),
    [skills, query, chip, skillGroup],
  );

  const toolGroup = useMemo(
    () => (toolset: string | undefined) => {
      const group = toolGroupOf(toolset);
      return group === undefined ? s.groupOther : s.toolGroups[group];
    },
    [s],
  );
  const toolChipCounts = useMemo(() => {
    const counts = new Map<string, number>();
    for (const tool of tools.tools) {
      const key = toolGroup(tool.toolset);
      counts.set(key, (counts.get(key) ?? 0) + (matches(query, `${toolShownAs(tool).name} ${tool.name}`, toolShownAs(tool).does) ? 1 : 0));
    }
    return counts;
  }, [tools.tools, query, toolGroup]);

  const toolItems: GroupedItem[] = useMemo(
    () =>
      tools.tools
        .filter((tool) => {
          return matches(query, `${toolShownAs(tool).name} ${tool.name}`, toolShownAs(tool).does) && (chip === undefined || toolGroup(tool.toolset) === chip);
        })
        .map((tool) => ({
          key: tool.name,
          name: toolShownAs(tool).name,
          description: toolShownAs(tool).does,
          category: toolGroup(tool.toolset),
          dimmed: !tool.enabled,
          toggle: <RowToggle checked={tool.enabled} label={toolName(tool.name)} onToggle={(on) => tools.setEnabled(tool.name, on)} />,
        })),
    [tools, query, chip, toolGroup],
  );

  const tabs: readonly [Tab, string, number][] = [
    ['skills', s.skillsTitle, sum(skillChipCounts)],
    ['toolsets', s.toolsetsTitle, sum(toolChipCounts)],
    ['connectors', s.connectorsTitle, countConnectors(connectors.catalog, query)],
  ];
  const active = tab === 'skills' ? skills : tools;
  const items = tab === 'skills' ? skillItems : toolItems;
  const chipCounts = tab === 'skills' ? skillChipCounts : toolChipCounts;
  const emptyLabel = query.trim() !== '' ? s.noMatches : tab === 'skills' ? s.skillsEmpty : s.toolsEmpty;

  const rank: readonly string[] = [...TOOL_GROUPS.map((group) => s.toolGroups[group]), s.groupOther];
  const order = tab === 'skills' ? inOrder(s.groupEveryday, s.groupCoding) : (a: string, b: string) => rank.indexOf(a) - rank.indexOf(b);
  return (
    <Pane className="m-2 flex flex-col">
      <div className="px-7 pt-5.5">
        <h2 className="text-2xl font-[640] tracking-[-0.022em] text-text-primary">{t().pages.skills}</h2>
        <p className="mt-1 text-[13px] text-text-secondary">{s.about}</p>
        <div className="mt-3.5 flex items-center gap-3">
          <SearchField
            label={s.searchLabel}
            placeholder={s.searchPlaceholder}
            className="flex-1"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          <Segmented
            label={t().pages.skills}
            value={tab}
            onChange={(next) => {
              setTab(next);
              setChip(undefined);
            }}
            options={tabs.map(([id, title, count]) => ({ id, label: `${title} ${count}` }))}
          />
        </div>
      </div>

      {tab === 'connectors' ? (
        <div className="soft-ends mt-3 min-h-0 flex-1 overflow-y-auto px-7 pb-6">
          <McpPanel vm={connectors} query={query} />
        </div>
      ) : (
        <>
          <CategoryChips counts={chipCounts} chip={chip} onChip={setChip} label={t().pages.skills} allLabel={s.chipAll} total={sum(chipCounts)} order={order} />
          <div key={tab} className="soft-ends min-h-0 flex-1 overflow-y-auto px-7 pt-2 pb-6">
            {active.loading && (
              <div className="flex justify-center py-6">
                <Loader />
              </div>
            )}
            {active.error !== undefined && <ErrorState compact description={active.error} />}
            {!active.loading && active.error === undefined && (
              <GroupedRows items={items} emptyLabel={emptyLabel} order={order} />
            )}
          </div>
        </>
      )}
    </Pane>
  );
}
