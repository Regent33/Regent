import { t } from '@/shared/i18n/t';
import { clearEditorContext, setContextEnabled, useEditorContext } from '@/shared/state/openFile';
import { CloseIcon, WorktreeIcon } from '@/shared/ui/icons';

export function ComposerContext() {
  const s = t().chat.composer;
  const editorContext = useEditorContext();
  return (
    <>
      {' '}
      {editorContext.path !== undefined || editorContext.folder !== undefined ? (
        <div
          className={`mb-1.5 flex w-fit max-w-full items-center gap-1 rounded-md pr-1 text-[11px] ${
            editorContext.enabled ? 'bg-hover' : 'opacity-60'
          }`}
        >
          <button
            type="button"
            aria-pressed={editorContext.enabled}
            title={editorContext.enabled ? s.contextOnHint : s.contextOffHint}
            className={`flex min-w-0 items-center gap-1.5 px-2 py-0.5 ${
              editorContext.enabled ? 'text-text-secondary' : 'text-text-tertiary line-through'
            }`}
            onClick={() => setContextEnabled(!editorContext.enabled)}
          >
            <WorktreeIcon className="size-3 shrink-0" />
            <span className="truncate">
              {editorContext.path ?? editorContext.folder}
              {editorContext.hasSelection && editorContext.path !== undefined
                ? ` · ${s.contextSelection}`
                : ''}
            </span>
          </button>
          <button
            type="button"
            aria-label={s.contextClear}
            title={s.contextClear}
            className="shrink-0 cursor-pointer p-0.5 text-text-tertiary hover:text-text-primary"
            onClick={clearEditorContext}
          >
            <CloseIcon className="size-3" />
          </button>
        </div>
      ) : null}
    </>
  );
}
