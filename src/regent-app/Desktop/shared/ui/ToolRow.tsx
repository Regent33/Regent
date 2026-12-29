// One step Regent took: the tool, what it worked on, and how it went. A step
// that wrote code opens to show it.
import { t } from '@/shared/i18n/t';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { ErrorIcon, WrenchIcon } from '@/shared/ui/icons';
import { ChevronRightIcon } from '@/shared/ui/iconsShell';
import { Loader } from '@/shared/ui/Loader';
import { PathText } from '@/shared/ui/PathText';
import { toolName } from '@/shared/ui/toolName';
import { CodeDisclosure, DiffView } from '@/shared/ui/ToolCode';

type Step = Extract<TranscriptItem, { kind: 'tool' }>;
const ROW = 'flex items-center gap-2.5 px-3.25 py-1.25 text-[13px] text-text-secondary';

function Said({ item }: { item: Step }) {
  return (
    <>
      <WrenchIcon className="size-3.75 shrink-0 text-text-tertiary" />
      <span className="shrink-0" title={item.name}>{toolName(item.name)}</span>
      {item.detail !== undefined && (
        <span className="truncate font-mono text-xs text-text-tertiary">
          <PathText text={item.detail.replaceAll('\\\\?\\', '')} />
        </span>
      )}
      {item.adds !== undefined && <span className="shrink-0 font-mono text-xs text-accent-hover">+{item.adds}</span>}
      {item.dels !== undefined && item.dels > 0 && <span className="shrink-0 font-mono text-xs text-danger">−{item.dels}</span>}
      {!item.done && <Loader />}
      {item.done && item.isError === true && <ErrorIcon className="size-3.5 shrink-0 text-danger" />}
    </>
  );
}

export function ToolRow({ item }: { item: Step }) {
  const { code } = item;
  if (code === undefined) {
    return (
      <p className={ROW}>
        <Said item={item} />
      </p>
    );
  }
  const s = t().chat.transcript.code;
  return (
    <details className="group">
      <summary className={`${ROW} cursor-pointer list-none hover:text-text-primary [&::-webkit-details-marker]:hidden`}>
        <Said item={item} />
        <ChevronRightIcon className="ml-auto size-3.5 shrink-0 text-text-tertiary transition-transform group-open:rotate-90" />
      </summary>
      <div className="mx-1.25 mt-0.5 mb-1.25 overflow-hidden rounded-md bg-well">
        {code.kind === 'replace' && code.before !== undefined && code.after !== undefined ? (
          <DiffView before={code.before} after={code.after} />
        ) : (
          <>
            {code.before !== undefined && <CodeDisclosure label={s.before} text={code.before} />}
            {code.after !== undefined && <CodeDisclosure label={s.code} text={code.after} />}
          </>
        )}
        {code.patch !== undefined && <CodeDisclosure label={s.patch} text={code.patch} />}
      </div>
    </details>
  );
}
