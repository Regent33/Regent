// Opens the microphone or camera the person chose.
import { mediaFailure } from './mediaAccess';

/** The chosen device, asked for by `exact`: WebView2 took `ideal` as nothing
 * and opened the first device every time (2026-12-22), so a choice made in
 * Settings did nothing. Undefined when nothing was chosen or it is unplugged:
 * the caller then opens the system's default instead of failing. */
export async function openChosen(
  kind: 'audio' | 'video',
  want: MediaTrackConstraints,
  id: string | undefined,
): Promise<MediaStream | undefined> {
  if (id === undefined) return undefined;
  try {
    return await navigator.mediaDevices.getUserMedia({ [kind]: { ...want, deviceId: { exact: id } } });
  } catch (cause) {
    if (mediaFailure(cause) === 'missing') return undefined;
    throw cause;
  }
}
