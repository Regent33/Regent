'use client';
// Camera device picker for Butler Mode — mirror of MicPicker. Device labels
// are hidden until a camera permission exists, so with none granted we show a
// one-click "enable" that prompts, then re-enumerates. The choice persists to
// localStorage (shared/infrastructure/camera) — Butler reads it.
import { useCallback, useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { FieldRow, SelectField } from '@/features/settings/presentation/primitives';
import { MediaGrantControl } from '@/features/settings/presentation/MediaGrantControl';
import { useMediaGrant } from '@/features/settings/viewmodels/useMediaGrant';
import { mediaFailureMessage } from '@/shared/infrastructure/mediaAccess';
import {
  type CameraDevice,
  enumerateCameras,
  getCameraDeviceId,
  setCameraDeviceId,
} from '@/shared/infrastructure/camera';

export function CameraPicker() {
  const s = t().settings.voice;
  const [devices, setDevices] = useState<readonly CameraDevice[]>([]);
  const [selected, setSelected] = useState(getCameraDeviceId() ?? '');
  const [needsGrant, setNeedsGrant] = useState(false);

  const refresh = useCallback(async () => {
    const list = await enumerateCameras();
    // Empty deviceIds ⇒ no permission yet (the browser withholds ids/labels).
    setNeedsGrant(list.length === 0 || list.every((d) => d.deviceId === ''));
    setDevices(list.filter((d) => d.deviceId !== ''));
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const { problem, grant } = useMediaGrant('camera', refresh);

  const pick = (id: string) => {
    setSelected(id);
    setCameraDeviceId(id);
  };

  return (
    <FieldRow
      label={s.cameraLabel}
      description={problem === undefined ? s.cameraHint : mediaFailureMessage('camera', problem)}
      control={
        needsGrant ? (
          <MediaGrantControl
            kind="camera"
            label={s.cameraGrant}
            problem={problem}
            onGrant={() => void grant()}
          />
        ) : (
          <SelectField
            label={s.cameraLabel}
            value={selected}
            onChange={pick}
            options={[
              { value: '', label: s.cameraDefault },
              ...devices.map((d) => ({ value: d.deviceId, label: d.label })),
            ]}
          />
        )
      }
    />
  );
}
