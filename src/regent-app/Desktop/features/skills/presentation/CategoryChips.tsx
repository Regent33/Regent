// The categories of a tab, with how many match: "All" first, then one each.
import { Segmented } from '@/shared/ui/Segmented';

export function CategoryChips({ counts, chip, onChip, label, allLabel, total, order }: {
  counts: ReadonlyMap<string, number>;
  chip?: string;
  onChip: (chip?: string) => void;
  label: string;
  allLabel: string;
  total: number;
  /** How the groups are sorted. */
  order: (a: string, b: string) => number;
}) {
  const rows = [...counts.entries()].sort(([a], [b]) => order(a, b));
  return (
    <div className="mt-3 px-7">
      <Segmented
        label={label}
        look="chips"
        wraps
        className="-m-0.5"
        value={chip ?? ''}
        onChange={(id) => onChip(id === '' ? undefined : id)}
        options={[
          { id: '', label: allLabel, count: total },
          ...rows.map(([name, count]) => ({ id: name, label: name, count })),
        ]}
      />
    </div>
  );
}
