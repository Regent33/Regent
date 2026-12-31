'use client';
// Bottom status strip: live gateway/model/cron/agents/context from the
// deacon, version. Placeholders mark slots whose feed hasn't reported yet: no
// fake data.
import { APP_VERSION } from '@/app/config/constants';
import { RELEASES_URL } from '@/features/shell/domain/updateStatus';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { modelName } from '@/shared/ui/displayModel';
import { useStatus } from '@/features/shell/viewmodels/useStatus';
import { useStatusSummary } from '@/features/shell/viewmodels/useStatusSummary';
import { useEngineGap } from '@/features/shell/viewmodels/useEngineGap';
import { useVoiceHealth } from '@/features/shell/viewmodels/useVoiceHealth';
import { useModelMenu } from '@/features/shell/viewmodels/useModelMenu';
import { StatusBarModelMenu } from '@/features/shell/presentation/StatusBarModelMenu';
import { UpdateNotice } from '@/features/shell/presentation/UpdateNotice';
import {
  AgentsPopover,
  CronPopover,
} from '@/features/shell/presentation/StatusBarInfoPopovers';
import { ContextPopover } from '@/features/shell/presentation/ContextPopover';
import { GatewayPopover } from '@/features/shell/presentation/GatewayPopover';

// Small ASR/TTS warmup dot: green when models are loaded + warm, amber-pulsing
// while the server is answering but still warming, amber and still when it's from
// another version, gray when it isn't running.
function VoiceIndicator() {
  const s = t().shell.status;
  const health = useVoiceHealth();
  const label = { ready: s.voiceReady, warming: s.voiceWarming, old: s.voiceOld, down: s.voiceOffline }[health];
  const dot = { ready: 'bg-accent', warming: 'bg-amber-500 animate-pulse', old: 'bg-amber-500', down: 'bg-stroke-primary' }[health];
  return (
    <span className="flex items-center gap-1.5" title={health === 'old' ? s.voiceOldWhy : `${s.voiceTitle}: ${label}`}>
      <span aria-hidden className={`size-1.5 rounded-full ${dot}`} />
      {label}
    </span>
  );
}

export function StatusBar() {
  const s = t().shell.status;
  const { model, refreshModel } = useStatus();
  const { cronEnabled, cronTotal, cronNextRunAt, agentsCount, agentNames, activeSessions } = useStatusSummary();
  const modelMenu = useModelMenu(refreshModel);
  const gap = useEngineGap();

  return (
    <footer className="flex min-w-0 select-none items-center gap-4.5 px-1.5 text-xs whitespace-nowrap text-text-secondary tabular-nums">
      <GatewayPopover
        model={model}
        activeSessions={activeSessions}
        cronEnabled={cronEnabled}
        cronTotal={cronTotal}
      />
      <VoiceIndicator />
      <AgentsPopover agentsCount={agentsCount} agentNames={agentNames} activeSessions={activeSessions} />
      <CronPopover cronEnabled={cronEnabled} cronTotal={cronTotal} cronNextRunAt={cronNextRunAt} />
      <ContextPopover model={model} />
      <span className="ml-auto" />
      {gap.length > 0 && (
        <button
          type="button"
          aria-label={s.engineGap.label}
          title={s.engineGap.title(gap.join(', '))}
          className="flex cursor-pointer items-center gap-1 text-text-secondary hover:text-text-primary"
          onClick={() => openExternal(RELEASES_URL)}
        >
          <span aria-hidden className="size-1.5 rounded-full bg-amber-500" />
          {s.engineGap.label}
        </button>
      )}
      <UpdateNotice />
      <StatusBarModelMenu menu={modelMenu} label={model === undefined ? s.placeholder : modelName(model)} id={model} />
      <span>v{APP_VERSION}</span>
    </footer>
  );
}
