import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { askVoice } from '@/shared/state/callFace';
import { checkLive } from '../data/checkLive';
import type { LiveStatus } from '../domain/liveVoice';

export function useLiveVoice() {
  const [status, setStatus] = useState<LiveStatus>();
  const [model, setModel] = useState('off');
  const [slot, setSlot] = useState(1);
  const [workspace, setWorkspace] = useState('');
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [testing, setTesting] = useState(false);
  const [busy, setBusy] = useState(false);
  const [revision, reload] = useState(0);

  useEffect(() => {
    let alive = true;
    void deaconRequest<LiveStatus>('voice.live', {}).then(result => {
      if (!alive) return;
      if (!result.ok) { setBusy(false); return setError(result.error.message); }
      const saved = result.value;
      setStatus(saved);
      setModel(saved.model);
      setSlot(saved.slot);
      setWorkspace(saved.workspace ?? '');
      setBusy(false);
    });
    return () => { alive = false; };
  }, [revision]);

  const selected = status?.models.find(row => row.id === model);
  const missing = model !== 'off' && !selected?.local && !selected?.keys.some(key => key.slot === slot);
  const dirty = status?.invalid || model !== status?.model ||
    (model !== 'off' && (slot !== status.slot || workspace !== (status.workspace ?? '')));
  const canApply = dirty && !missing && !busy && (!(selected?.workspace || selected?.local) || workspace.trim() !== '');

  function choose(id: string) {
    const row = status?.models.find(item => item.id === id);
    setModel(id);
    setSlot(id === status?.model ? status.slot : row?.keys[0]?.slot ?? 1);
    setWorkspace(id === status?.model ? status.workspace ?? '' : '');
    setNotice('');
    setError('');
  }

  async function apply() {
    if (!canApply || testing) return;
    setBusy(true);
    setError('');
    setNotice('');
    const result = await deaconRequest<{ note: string }>('voice.live_set',
      model === 'off' ? { model } : { model, slot, workspace: workspace.trim(), consent: true });
    if (!result.ok) {
      setBusy(false);
      return setError(result.error.message);
    }
    setNotice(result.value.note);
    reload(n => n + 1);
    void askVoice(); // Butler's face goes with the voice
  }

  const canTest = !!status?.ready && !dirty && !busy && !testing;
  async function testConnection() {
    if (!canTest) return;
    setTesting(true);
    setError('');
    setNotice('');
    const error = await checkLive(model, slot);
    if (error) setError(error);
    else setNotice(selected?.local ? t().settings.liveVoice.testLocalOk : t().settings.liveVoice.testOk);
    setTesting(false);
  }

  return { canTest, testConnection, testing, status, model, slot, workspace, setWorkspace, setSlot, choose, apply, canApply,
    selected, missing, busy, error, notice };
}
