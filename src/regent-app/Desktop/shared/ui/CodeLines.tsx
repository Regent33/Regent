// Lines of code with what came and went tinted. The words have the colours of
// their language; the ground tells what happened to the line.
import { useEffect, useMemo, useState } from 'react';
import { type CodeWord, highlightLines } from '@/shared/ui/markdown/highlighter';

export interface CodeLine {
  readonly kind: 'added' | 'removed' | 'hunk' | 'unchanged' | 'context';
  readonly text: string;
}

const GROUND = { added: 'bg-(--line-added)', removed: 'bg-(--line-removed)', hunk: 'bg-hover text-text-tertiary', unchanged: '', context: '' };

/** What `path` is written in, as the colours know it: its ending. */
export const languageOf = (path: string | undefined): string => path?.split(/[\\/]/).at(-1)?.split('.').slice(1).at(-1) ?? '';

/** The words of each line, once the colours are there; plain until then. */
function useWords(lines: readonly CodeLine[], language: string): CodeWord[][] | undefined {
  const code = useMemo(() => lines.map((line) => (line.kind === 'hunk' ? '' : line.text)).join('\n'), [lines]);
  const [words, setWords] = useState<{ code: string; lines: CodeWord[][] }>();
  useEffect(() => {
    let here = true;
    void highlightLines(code, language).then((found) => {
      if (here && found !== undefined) setWords({ code, lines: found });
    });
    return () => {
      here = false;
    };
  }, [code, language]);
  return words?.code === code ? words.lines : undefined;
}

/** `w-max min-w-full`: a tint spans the whole of a long line, not only what
 * shows of it before it is scrolled. */
export function CodeLines({ lines, language = '' }: { lines: readonly CodeLine[]; language?: string }) {
  const words = useWords(lines, language);
  return (
    <div className="shiki w-max min-w-full bg-transparent! font-mono text-[11.5px] leading-5 text-text-secondary">
      {lines.map((line, index) => {
        const its = line.kind === 'hunk' ? undefined : words?.[index];
        return (
          <div key={index} className={`whitespace-pre px-3.5 ${GROUND[line.kind]}`}>
            {its === undefined || its.length === 0 ? line.text || ' ' : its.map((word, i) => <span key={i} style={word.style}>{word.text}</span>)}
          </div>
        );
      })}
    </div>
  );
}

/** A patch as Regent writes it (`*** Update File: …`, `@@`, `+`, `-`). */
export function patchLines(patch: string): CodeLine[] {
  return patch
    .split('\n')
    .filter((line) => !/^\*\*\* (Begin|End) Patch/.test(line) && line !== '@@')
    .map((line) => {
      if (line.startsWith('+')) return { kind: 'added', text: line.slice(1) };
      if (line.startsWith('-')) return { kind: 'removed', text: line.slice(1) };
      if (line.startsWith('***') || line.startsWith('@@')) return { kind: 'hunk', text: line.replace(/^\*\*\* (\w+ File: )?/, '') };
      return { kind: 'context', text: line.replace(/^ /, '') };
    });
}

/** The files a patch is for. */
export const patchedFiles = (patch: string): string[] =>
  [...patch.matchAll(/^\*\*\* (?:Add|Update|Delete) File: (.+)$/gm)].map((m) => m[1].trim());
