'use client';
// What is said on a call, without a box around it: your words small, Regent's
// answer large under them. A question he asks, a wait or a problem stands in
// the same place. Where that is, and how large the type, useCallPaper decides.
import type { ReactNode, RefObject } from 'react';

export function CallWords({ say, ink, you, words, from, leaving, plain, onDark, children }: {
  say: RefObject<HTMLDivElement | null>;
  ink: RefObject<HTMLDivElement | null>;
  you: string;
  /** The words on this page of the answer, the first of them being number `from`. */
  words: readonly string[];
  from: number;
  leaving: boolean;
  /** Words fade in: no dots bring them. */
  plain: boolean;
  /** Over a map. */
  onDark: boolean;
  /** Instead of the words. */
  children?: ReactNode;
}) {
  return (
    <>
      <div ref={say} data-leaving={leaving || undefined} data-plain={plain || undefined} data-on-dark={onDark || undefined} className="call-words">
        {children ?? (
          <>
            {you !== '' && (
              <p key={you} data-line className="you">
                {you}
              </p>
            )}
            {words.length > 0 && (
              <p data-line className="him">
                {words.map((word, i) => (
                  <span key={from + i}>
                    {i > 0 && ' '}
                    <span data-word>{word}</span>
                  </span>
                ))}
              </p>
            )}
          </>
        )}
      </div>
      <div ref={ink} aria-hidden className="call-ink" />
    </>
  );
}
