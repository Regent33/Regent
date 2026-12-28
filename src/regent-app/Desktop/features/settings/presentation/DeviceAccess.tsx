'use client';
import { useRef, useState } from 'react';
import { openCamera } from '@/shared/infrastructure/camera';
import { openMic } from '@/shared/infrastructure/mic';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';

type Input = 'camera' | 'microphone';

export async function probeInput(kind: Input) {
  const stream = await (kind === 'camera' ? openCamera() : openMic());
  try {
    const track = kind === 'camera' ? stream.getVideoTracks()[0] : stream.getAudioTracks()[0];
    if (!track || track.readyState !== 'live') throw new Error('No live input');
    return track.label;
  } finally {
    stream.getTracks().forEach((track) => track.stop());
  }
}

export function DeviceAccess() {
  const s = t().settings.deviceAccess;
  const [checking, setChecking] = useState<Input>();
  const [message, setMessage] = useState('');
  const revision = useRef(0);
  const check = async (kind: Input) => {
    const id = ++revision.current;
    const name = s.kinds[kind];
    setChecking(kind);
    setMessage(s.waiting.replace('{kind}', name));
    const timer = window.setTimeout(() => {
      if (id !== revision.current) return;
      revision.current++;
      setChecking(undefined);
      setMessage(s.silent.replace('{kind}', name));
    }, 12000);
    try {
      const device = (await probeInput(kind)) || name;
      if (id === revision.current) setMessage(s.confirmed.replace('{device}', device));
    } catch (error) {
      if (id !== revision.current) return;
      const why = error instanceof DOMException && error.name === 'NotAllowedError' ? s.blocked : s.failed;
      setMessage(why.replace('{kind}', name));
    } finally {
      window.clearTimeout(timer);
      if (id === revision.current) setChecking(undefined);
    }
  };
  return (
    <div className="mt-4 space-y-2 text-xs text-text-secondary">
      <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
      <p>{s.hint}</p>
      <div className="flex flex-wrap gap-2">
        <Button size="sm" disabled={!!checking} onClick={() => void check('microphone')}>{s.checkMicrophone}</Button>
        <Button size="sm" disabled={!!checking} onClick={() => void check('camera')}>{s.checkCamera}</Button>
      </div>
      <p role="status">{message}</p>
      <p>{s.screenNote}</p>
    </div>
  );
}
