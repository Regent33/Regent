// The one reaction to a capture failure, shared by Butler and dictation: name
// it, and open Windows' privacy page only when that page is the fix.
import { type MediaKind, mediaFailure, mediaFailureMessage } from '@/shared/infrastructure/mediaAccess';
import { openPrivacySettings } from '@/shared/infrastructure/opener';

export function reportCaptureFailure(kind: MediaKind, cause: unknown): string {
  const failure = mediaFailure(cause);
  if (failure === 'blocked') openPrivacySettings(kind);
  return mediaFailureMessage(kind, failure);
}
