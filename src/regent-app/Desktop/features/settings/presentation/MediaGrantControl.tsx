'use client';
// The control a device picker shows before access exists: "Enable", or — when
// Windows blocks it — the settings page that fixes it plus a retry.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { openPrivacySettings } from '@/shared/infrastructure/opener';
import type { MediaFailure, MediaKind } from '@/shared/infrastructure/mediaAccess';

export function MediaGrantControl({
  kind,
  label,
  problem,
  onGrant,
}: {
  kind: MediaKind;
  label: string;
  problem: MediaFailure | undefined;
  onGrant: () => void;
}) {
  if (problem !== 'blocked') {
    return (
      <Button size="sm" onClick={onGrant}>
        {label}
      </Button>
    );
  }
  return (
    <div className="flex flex-wrap gap-2 sm:justify-end">
      <Button size="sm" onClick={() => openPrivacySettings(kind)}>
        {t().media.openSettings}
      </Button>
      <Button size="sm" variant="ghost" onClick={onGrant}>
        {t().media.tryAgain}
      </Button>
    </div>
  );
}
