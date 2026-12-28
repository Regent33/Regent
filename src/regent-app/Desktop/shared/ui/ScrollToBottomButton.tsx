'use client';
// Floating "jump to latest" affordance — shown when the transcript is
// scrolled up past the near-bottom threshold (see ChatView's scroll tracking).
import { t } from '@/shared/i18n/t';
import { ChevronDownIcon } from '@/shared/ui/icons';

export function ScrollToBottomButton({ onClick, className = 'bottom-3' }: { onClick: () => void; className?: string }) {
  const label = t().chat.composer.scrollToBottom;
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={`absolute left-1/2 z-10 flex size-8 -translate-x-1/2 items-center justify-center pop-sheet rounded-md text-text-secondary transition-colors motion-safe:animate-[fadeIn_120ms_var(--ease-pop)] hover:bg-hover hover:text-text-primary ${className}`}
    >
      <ChevronDownIcon className="size-4" />
    </button>
  );
}
