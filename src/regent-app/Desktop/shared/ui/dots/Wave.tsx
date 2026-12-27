// Regent at work: a wave running through a patch of dots (`wave`, app/paper.css).
import type { CSSProperties } from 'react';
import { t } from '@/shared/i18n/t';

const DOTS = Array.from({ length: 21 }, (_, i) => ({ '--x': i % 7, '--y': Math.floor(i / 7) }) as CSSProperties);

export function Wave({ className = '' }: { className?: string }) {
  return (
    <span role="status" className={`wave w-max ${className}`}>
      <span className="sr-only">{t().ui.loading}</span>
      {DOTS.map((style, i) => (
        <i key={i} style={style} />
      ))}
    </span>
  );
}
