// One step Regent took: the tool, what it worked on, and how it went. A step
// that wrote code is named after its file, and opens to show it.
import { t } from '@/shared/i18n/t';
import { relativeInside } from '@/shared/kernel/pathLinks';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { useLinkBase } from '@/shared/state/pathLinks';
import { ErrorIcon, WrenchIcon } from '@/shared/ui/icons';
import { ChevronRightIcon, PencilIcon } from '@/shared/ui/iconsShell';
import { Loader } from '@/shared/ui/Loader';
import { PathText } from '@/shared/ui/PathText';
import { CodeWindow, filesOf } from '@/shared/ui/ToolCode';
import { toolName } from '@/shared/ui/toolName';

type Step = Extract<TranscriptItem, { kind: 'tool' }>;
const ROW = 'flex items-center gap-2.5 px-3.25 py-1.25 text-[13px] text-text-secondary';

/** The name first: a long folder cut the name off, which says the most. */
function File({ path, more }: { path: string; more: number }) {
  const at = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
  return (
    <>
      <span className="shrink-0 text-text-primary">{path.slice(at + 1)}</span>
      {at > 0 && <span className="min-w-0 truncate text-xs text-text-tertiary">{path.slice(0, at)}</span>}
      {more > 0 && <span className="shrink-0 text-xs text-text-tertiary">{t().chat.transcript.moreFiles(more)}</span>}
    </>
  );
}

function Said({ item }: { item: Step }) {
  const base = useLinkBase();
  // Within the open folder a path starts there.
  const here = (path: string) => {
    const plain = path.replaceAll('\\\\?\\', '');
    return base === undefined ? plain : (relativeInside(plain, base) ?? plain);
  };
  const files = item.code === undefined ? [] : filesOf(item.code);
  const detail = files.length > 0 && !item.isError ? undefined : item.detail;
  const Sign = files.length > 0 ? PencilIcon : WrenchIcon;
  return (
    <>
      <Sign className="size-3.75 shrink-0 text-text-tertiary" />
      {files.length > 0 ? <File path={here(files[0])} more={files.length - 1} /> : <span className="shrink-0" title={item.name}>{toolName(item.name)}</span>}
      {detail !== undefined && (
        <span className="truncate font-mono text-xs text-text-tertiary">
          <PathText text={here(detail)} />
        </span>
      )}
      {item.adds !== undefined && item.adds > 0 && <span className="shrink-0 font-mono text-xs text-accent-hover">+{item.adds}</span>}
      {item.dels !== undefined && item.dels > 0 && <span className="shrink-0 font-mono text-xs text-danger">−{item.dels}</span>}
      {item.exit !== undefined && <span className="shrink-0 font-mono text-xs text-danger">exit {item.exit}</span>}
      {!item.done && <Loader />}
      {item.done && item.isError === true && <ErrorIcon className="size-3.5 shrink-0 text-danger" />}
    </>
  );
}

/** `show`: its code is open, as the newest of a running task. */
export function ToolRow({ item, show = false }: { item: Step; show?: boolean }) {
  const { code } = item;
  if (code === undefined) {
    return (
      <p className={ROW}>
        <Said item={item} />
      </p>
    );
  }
  return (
    <details className="group" open={show}>
      <summary title={toolName(item.name)} className={`${ROW} cursor-pointer list-none hover:text-text-primary [&::-webkit-details-marker]:hidden`}>
        <Said item={item} />
        <ChevronRightIcon className="ml-auto size-3.5 shrink-0 text-text-tertiary transition-transform group-open:rotate-90" />
      </summary>
      <CodeWindow code={code} along={show} />
    </details>
  );
}
