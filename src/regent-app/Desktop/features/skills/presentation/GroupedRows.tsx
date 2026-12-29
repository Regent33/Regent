'use client';
// Grouped section list shared by the Skills and Toolsets tabs: one
// heading per category, each followed by its rows (name + description left,
// toggle right). Categories are pre-computed by the caller (see SkillsView) —
// this component only buckets and renders.
import type { ReactNode } from 'react';

export interface GroupedItem {
  readonly key: string;
  readonly name: string;
  readonly description?: string;
  readonly category: string;
  readonly dimmed?: boolean;
  readonly toggle: ReactNode;
}

function Row({ name, description, dimmed, toggle }: Omit<GroupedItem, 'category' | 'key'>) {
  return (
    <div
      className={`flex items-start gap-3.5 py-2 ${
        dimmed === true ? 'opacity-55' : ''
      }`}
    >
      <div className="min-w-0 flex-1">
        <p className="truncate text-[13.5px] font-[580] text-text-primary">{name}</p>
        {description !== undefined && <p className="line-clamp-2 text-[12.5px]/[1.4] text-text-secondary">{description}</p>}
      </div>
      {toggle}
    </div>
  );
}

export function GroupedRows({
  items,
  emptyLabel,
  order,
}: {
  items: readonly GroupedItem[];
  emptyLabel: string;
  /** How the groups are sorted. */
  order: (a: string, b: string) => number;
}) {
  if (items.length === 0) {
    return <p className="py-4 text-[13px] text-text-tertiary">{emptyLabel}</p>;
  }

  const groups = new Map<string, GroupedItem[]>();
  for (const item of items) {
    const list = groups.get(item.category) ?? [];
    list.push(item);
    groups.set(item.category, list);
  }

  const ordered = [...groups.entries()].sort(([a], [b]) => order(a, b));

  return (
    <div className="flex flex-col gap-5 pt-2">
      {ordered.map(([category, rows]) => (
        <section key={category}>
          <h3 className="pb-1 text-[13px] font-[550] text-text-tertiary">
            {category}
          </h3>
          <div className="grid grid-cols-1 gap-x-6.5 min-[860px]:grid-cols-2">
            {rows.map(({ key, ...item }) => (
              <Row key={key} {...item} />
            ))}
          </div>
        </section>
      ))}
    </div>
  );
}
