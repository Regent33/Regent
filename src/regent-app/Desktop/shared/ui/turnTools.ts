// What a chat lets you do with its turns. It comes from the page, so a
// transcript elsewhere (a background job's) only offers Copy.
import { createContext } from 'react';

export interface TurnTools {
  /** Nothing is being written right now. */
  readonly ready: boolean;
  /** Whether Regent himself got this message, so it can be sent again. */
  readonly mine: (text: string) => boolean;
  /** Send other words in place of the message at `at`; what followed goes. */
  readonly edit: (at: number, text: string) => void;
  /** Ask again for the turn the item at `at` belongs to. */
  readonly again: (at: number) => void;
}

export const TurnToolsContext = createContext<TurnTools | undefined>(undefined);
