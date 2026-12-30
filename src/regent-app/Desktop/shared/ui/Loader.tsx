// The loading indicator: the word "Working" with the shades' glare running
// through it (`shimmer-text` in app/brand.css), in the colour of whatever it
// sits in, so it reads in a muted row and on a button's label alike. Never
// the literal "Loading…". Reduced motion: the word, still.
import { t } from '@/shared/i18n/t';

export function Loader({ className = '' }: { className?: string }) {
  return (
    <span role="status" className={`shimmer-text ${className}`}>
      {t().ui.loading}
    </span>
  );
}
