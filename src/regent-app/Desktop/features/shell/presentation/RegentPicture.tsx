'use client';
// Regent's picture beside the name: the glasses on a scrap of the paper (pearl
// in dark mode, like REGENT), or the app icon (Settings, Appearance).
import appIcon from '@/src-tauri/icons/128x128.png';
import { type Appearance, useAppearance } from '@/shared/state/appearance';
import { GlassShades } from '@/shared/ui/shades/GlassShades';

export function RegentPicture({ show, small = false }: { show?: Appearance['picture']; small?: boolean }) {
  const chosen = useAppearance('picture');
  return (
    <span
      aria-hidden
      // One cell as large as the tile: the glasses are wider than the small one,
      // and a cell of their own width began at its left edge and pushed them right.
      className={`regent-picture grid shrink-0 place-items-center overflow-hidden [grid-template:100%/100%] ${small ? 'size-5.5 rounded-sm' : 'size-7.5 rounded-lg'}`}
    >
      {(show ?? chosen) === 'icon' ? (
        <img src={appIcon} alt="" className="size-full" />
      ) : (
        <GlassShades px={1} sweep="none" float={false} className={small ? 'scale-75' : undefined} />
      )}
    </span>
  );
}
