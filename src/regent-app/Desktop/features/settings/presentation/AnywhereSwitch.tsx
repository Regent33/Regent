'use client';
// Settings → Voice → Regent anywhere: holding Ctrl + Alt in any app talks to
// Regent. On by default (the first hold asks); turning it on here is the
// owner agreeing, off stops the keys reaching Regent at all, at once.
// Below it, "Hey Regent": off by default, since it keeps the microphone open.
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Switch } from '@/shared/ui/Switch';
import { FieldRow } from '@/features/settings/presentation/primitives';
import { type AnywhereStatus, readAnywhere, saveAnywhere, watchAnywhere } from '@/shared/infrastructure/voice/anywhere';
import { wakeSupport } from '@/shared/infrastructure/voice/ensure';

export function AnywhereSwitch() {
  const s = t().settings.voice;
  const [saved, setSaved] = useState<AnywhereStatus>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [old, setOld] = useState(false);
  useEffect(() => {
    let live = true;
    void readAnywhere().then((now) => live && setSaved(now));
    const unwatch = watchAnywhere(setSaved);
    return () => {
      live = false;
      unwatch();
    };
  }, []);
  const wake = saved !== undefined && saved.enabled && saved.wake;
  useEffect(() => {
    let live = true;
    if (wake) void wakeSupport().then((state) => live && setOld(state === 'old'));
    return () => {
      live = false;
      setOld(false);
    };
  }, [wake]);
  const save = (change: { enabled: boolean } | { wake: boolean }) => {
    setBusy(true);
    setError(null);
    void saveAnywhere(change).then(async (failed) => {
      if (failed === null) setSaved(await readAnywhere());
      setError(failed);
      setBusy(false);
    });
  };
  const waiting = busy || saved === undefined;
  return (
    <>
      <FieldRow
        label={s.anywhereLabel}
        description={s.anywhereHint}
        control={
          <Switch
            checked={saved?.enabled ?? true}
            disabled={waiting}
            onChange={(enabled) => save({ enabled })}
            label={s.anywhereLabel}
          />
        }
      />
      <FieldRow
        label={s.wakeLabel}
        description={s.wakeHint}
        control={
          <Switch checked={wake} disabled={waiting} onChange={(on) => save({ wake: on })} label={s.wakeLabel} />
        }
      />
      {old && <p role="status" className="py-1 text-xs text-text-secondary">{s.wakeOld}</p>}
      {error !== null && <p role="alert" className="py-1 text-xs text-danger">{error}</p>}
    </>
  );
}
