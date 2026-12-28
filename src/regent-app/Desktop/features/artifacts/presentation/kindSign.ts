// The icon and the word for a kind of file, on the wall and on a chat's cards.
import { t } from '@/shared/i18n/t';
import { CodeFileIcon, MovieIcon, MusicIcon, SheetIcon, SlidesIcon } from '@/shared/ui/iconsPages';
import { PictureIcon } from '@/shared/ui/iconsSettings';
import { PageIcon } from '@/shared/ui/iconsShell';
import type { Thing } from '../domain/things';

export function signOf({ kind, shelf }: Pick<Thing, 'kind' | 'shelf'>) {
  if (kind === 'PowerPoint') return SlidesIcon;
  if (kind === 'Sound') return MusicIcon;
  if (kind === 'Excel' || kind === 'Table') return SheetIcon;
  return { documents: PageIcon, pictures: PictureIcon, clips: MovieIcon, code: CodeFileIcon }[shelf ?? 'documents'];
}

/** Word, Excel, PowerPoint and PDF are names and stay as they are. */
export function kindText(kind: string | undefined): string {
  const s = t().artifacts;
  return kind === undefined ? s.file : ((s.kinds as Record<string, string>)[kind] ?? kind);
}
