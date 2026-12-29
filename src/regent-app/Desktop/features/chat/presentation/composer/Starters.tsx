// Three first messages under a new chat's box. One press writes it there, to
// finish or send.
import { t } from '@/shared/i18n/t';
import { BellIcon, PageIcon, ScheduleIcon } from '@/shared/ui/iconsShell';

const ICONS = [ScheduleIcon, PageIcon, BellIcon];

export function Starters({ onPick }: { onPick: (text: string) => void }) {
  return (
    <div data-words className="mx-auto mt-3.5 flex w-max max-w-full flex-wrap justify-center gap-1">
      {t().home.starters.map(({ label, text }, i) => {
        const Icon = ICONS[i]!;
        return (
          <button
            key={label}
            type="button"
            className="group flex h-8 cursor-pointer items-center gap-2 rounded-md px-3 text-[13px] font-medium whitespace-nowrap text-text-secondary hover:bg-hover hover:text-text-primary"
            onClick={() => onPick(text)}
          >
            <Icon className="size-3.75 group-hover:text-accent" />
            {label}
          </button>
        );
      })}
    </div>
  );
}
