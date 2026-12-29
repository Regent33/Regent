'use client';
// How many agents work at once on one request: beside the Swarm switch in the
// effort card, and in Settings. Ultra uses the number too, so it is there at
// Ultra while the switch is off.
import { t } from '@/shared/i18n/t';
import { SWARM, swarmAgentsStore } from './settings';
import { useSwarm } from './useEffort';

const STEP = 'grid size-7 cursor-pointer place-items-center rounded-md text-base leading-none text-text-primary transition-[scale] duration-150 hover:bg-hover active:scale-[0.94] disabled:pointer-events-none disabled:opacity-40';

export function AgentsStepper() {
  const s = t().effort.swarm;
  const { agents } = useSwarm();
  const put = (n: number) => void swarmAgentsStore.select(n);
  return (
    <div role="group" aria-label={s.at} className="flex shrink-0 items-center rounded-md bg-well p-0.5">
      <button type="button" aria-label={s.fewer} title={s.fewer} className={STEP} disabled={agents <= SWARM.fewest} onClick={() => put(agents - 1)}>
        <span aria-hidden>−</span>
      </button>
      <output aria-live="polite" className="w-7 text-center text-[13px] font-[580] text-text-primary tabular-nums">
        {agents}
      </output>
      <button type="button" aria-label={s.more} title={s.more} className={STEP} disabled={agents >= SWARM.most} onClick={() => put(agents + 1)}>
        <span aria-hidden>+</span>
      </button>
    </div>
  );
}
