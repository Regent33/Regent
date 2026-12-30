// Regent anywhere's look at the screen: shared for one conversation, and read
// as it opens. Split from useCompanion (file-size rule).
import { shareCallScreen } from '@/features/butler/data/screenShare';
import { openEngine, postLook } from '@/features/companion/data/look';

export function screenLook(onLook: () => void, onFail: (why: string) => void) {
  let share: ReturnType<typeof shareCallScreen> | null = null;
  return {
    /** The first share's handshake, while there is one. */
    ready: () => share?.ready,
    start: (mine: AbortSignal, where: () => Parameters<typeof postLook>[0]) => {
      void openEngine().then(async (ok) => {
        if (!ok || mine.aborted) return;
        share ??= shareCallScreen();
        const grant = share;
        if (!(await grant.ready)) {
          if (!mine.aborted && share === grant) {
            grant.stop();
            share = null;
            onFail('Screen sharing failed. Check the voice server and retry.');
          }
          return;
        }
        if (mine.aborted) return;
        onLook();
        await postLook(where());
      }).catch(() => undefined);
    },
    stop: () => {
      share?.stop();
      share = null;
    },
  };
}
