// What a Library page says, one line per claim, under the file or web page it
// came from. Lines a person wrote in the folder say so.
import { t } from '@/shared/i18n/t';
import { bySource, type Claim } from '@/features/graph/domain/memory';

export function Claims({ claims }: { claims: readonly Claim[] }) {
  return bySource(claims).map(({ source, lines }) => (
    <section key={source ?? ''} className="pt-1.5">
      <h3 className="break-words text-xs text-text-tertiary">{source ?? t().graph.library.yours}</h3>
      <ul className="mt-1 list-disc space-y-1.5 pl-4 text-sm leading-relaxed text-text-secondary marker:text-text-tertiary">
        {lines.map((line, i) => (
          <li key={i} className="break-words">
            {line}
          </li>
        ))}
      </ul>
    </section>
  ));
}
