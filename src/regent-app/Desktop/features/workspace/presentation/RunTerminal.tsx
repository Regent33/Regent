'use client';
// The terminal under a code block that was run: the owner's own shell, in this
// chat's folder. It stays usable (an answer to a question, Ctrl+C), and closing
// it ends what runs in it.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CloseIcon } from '@/shared/ui/icons';
import { TerminalInstance } from '@/features/workspace/presentation/TerminalInstance';

const nothing = () => undefined;

export default function RunTerminal({ sessionId, code, onClose }: {
  sessionId: string | undefined;
  code: string;
  onClose: () => void;
}) {
  const close = t().chat.markdown.runClose;
  return (
    <div className="relative h-56 border-t border-stroke-secondary bg-surface">
      <TerminalInstance sessionId={sessionId} visible onExit={nothing} onNewTerminal={nothing} run={code} />
      <Button variant="ghost" size="iconSm" className="absolute top-1.5 right-1.5 z-10" title={close} aria-label={close} onClick={onClose}>
        <CloseIcon className="size-3.5" />
      </Button>
    </div>
  );
}
