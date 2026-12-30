// Regent anywhere's first-hold consent: the saved answer (and the saved
// switch, applied to the shell's Ctrl + Alt hook), the card while it waits,
// and saving the owner's answer. Split from useCompanion (file-size rule).
import { t } from '@/shared/i18n/t';
import { type Consent, applyAnywhere, readAnywhere, saveAnywhere, watchAnywhere } from '@/shared/infrastructure/voice/anywhere';

export interface ConsentGate {
  /** The owner agreed: the keys may listen and read the screen. */
  readonly allowed: () => boolean;
  /** The card is up, waiting for its buttons (the keys don't answer it). */
  readonly asking: () => boolean;
  readonly ask: () => void;
  /** Esc: the card goes unanswered, and asks again next time. */
  readonly cancel: () => void;
  /** Saves the answer; `done` gets what to tell the owner. */
  readonly answer: (allowed: boolean, done: (notice: string) => void) => void;
}

export function consentGate(): ConsentGate {
  let consent: Consent = null;
  let asking = false;
  // The saved switch decides whether the shell listens for the keys at all.
  void readAnywhere().then((saved) => {
    consent = saved.consent;
    void applyAnywhere(saved.enabled);
  });
  // Turning a switch on in Settings is agreeing too, without a restart.
  watchAnywhere((saved) => {
    consent = saved.consent;
  });
  return {
    allowed: () => consent === 'allowed',
    asking: () => asking,
    ask: () => {
      asking = true;
    },
    cancel: () => {
      asking = false;
    },
    answer: (allowed, done) => {
      if (!asking) return;
      asking = false;
      consent = allowed ? 'allowed' : 'declined';
      const said = t().butler.companion;
      void saveAnywhere({ consent }).then((failed) => done(failed ?? (allowed ? said.allowed : said.declined)));
    },
  };
}
