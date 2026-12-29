// What the call bar says about the camera when it needs the owner's attention.
// Pure, so every sentence is pinned by a test instead of read off a screenshot.
import type { CameraView } from '@/features/butler/viewmodels/useCameraControl';

interface CameraCopy {
  readonly cameraBlack: (camera: string) => string;
  readonly cameraNoPicture: (camera: string) => string;
  readonly cameraFailed: (camera: string) => string;
  readonly cameraLost: (camera: string) => string;
}

/** The problem in one sentence, or undefined when the camera is simply on or off. */
export function cameraNotice(view: CameraView, copy: CameraCopy): string | undefined {
  if (view.error === 'open') return copy.cameraFailed(view.device);
  if (view.error === 'lost') return copy.cameraLost(view.device);
  if (view.state !== 'black') return undefined;
  return view.cause === 'nopicture'
    ? copy.cameraNoPicture(view.device)
    : copy.cameraBlack(view.device);
}
