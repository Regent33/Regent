'use client';
// What an app needs before Regent can talk in it, on the masked key rows of
// Settings.
import { useState } from 'react';
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import type { useApiKeys } from '@/features/settings/viewmodels/useApiKeys';
import { t } from '@/shared/i18n/t';
import { restartGateway, useGateway } from '@/shared/state/gateway';
import { Button } from '@/shared/ui/Button';
import { openExternal } from '@/shared/infrastructure/opener';
import { gatewayFields, type GatewayPlatform } from '../domain/platforms';

const BOT_FATHER = 'https://t.me/BotFather';
/** What each of the others needs. */
const GUIDE = 'https://github.com/Regent33/Regent/blob/main/docs/QUICKSTART.md#6-messaging-platforms';

export function PlatformSetup({ platform, vm }: { platform: GatewayPlatform; vm: ReturnType<typeof useApiKeys> }) {
  const s = t().messaging;
  const [checked, setChecked] = useState(false);
  const { fields, missing } = gatewayFields(platform, vm.keys);
  const { gateway, busy } = useGateway();
  return (
    <div>
      {platform.id === 'telegram' && (
        <ol className="mt-3 list-decimal space-y-1.5 pl-5 text-[13.5px] text-text-primary">
          {s.telegram.map((step) => (
            <li key={step}>{step}</li>
          ))}
        </ol>
      )}
      <Button size="sm" variant="secondary" className="mt-3" onClick={() => openExternal(platform.id === 'telegram' ? BOT_FATHER : GUIDE)}>
        {platform.id === 'telegram' ? s.openBot : s.guide}
      </Button>
      {fields.map((key) => (
        <ApiKeyRow
          key={key.name}
          entry={key}
          saving={vm.savingName === key.name}
          onSave={vm.save}
          onRemove={vm.remove}
        />
      ))}
      {fields.some((key) => key.name === 'WECHAT_ENCODING_AES_KEY' && !key.set) && (
        <p className="mt-3 text-[13px] text-text-primary">{s.wechat}</p>
      )}
      <p className="mt-3 text-[13px] text-text-secondary">{s.fields}</p>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <Button size="sm" variant="secondary" onClick={() => setChecked(true)}>
          {s.check}
        </Button>
        {gateway?.state === 'running' && (
          <Button size="sm" variant="secondary" disabled={busy !== undefined} onClick={() => void restartGateway()}>
            {busy === undefined ? s.restart : s.gateway.starting}
          </Button>
        )}
        {checked && (
          <p role="status" className="min-w-0 break-words text-[13px] text-text-secondary">
            {missing.length > 0 ? s.missing(missing.join(', ')) : s.present}
          </p>
        )}
      </div>
    </div>
  );
}
