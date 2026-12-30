// What draws the files an answer made, under it. It comes from the page (a chat
// shows cards), so a transcript knows nothing of the Artifacts feature.
import { type ComponentType, createContext } from 'react';
import type { MadeFile } from '@/shared/kernel/transcript';

/** `text`: the answer's own words. Nothing outside a chat. */
export const MadeView = createContext<ComponentType<{ files: readonly MadeFile[]; text: string }> | undefined>(undefined);
