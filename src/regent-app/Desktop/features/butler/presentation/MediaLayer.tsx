'use client';
// Holds what Butler has shown in this call and puts the newest on the media
// card. It opens in the middle; when a map or diagram takes the stage, or the
// talk moves on, it steps aside instead of vanishing. Closing the last one
// gives the stage back to the voice.
import { useEffect, useState } from 'react';
import { type ContentItem, showItem } from '@/features/butler/domain/content';
import { MediaCard } from '@/features/butler/presentation/MediaCard';
import { onStageSize, type StageSize, stageSize } from '@/features/butler/viewmodels/stageSize';

export function MediaLayer({
  content,
  centred,
  panels,
  wordsAt,
  z,
  onFocus,
  onEmpty,
}: {
  /** What this turn handed over; a new array means show it. */
  content: readonly ContentItem[];
  centred: boolean;
  panels: number;
  /** Where his words begin on a page this large, when they stand at the side too. */
  wordsAt: (view: StageSize) => number | undefined;
  z: number;
  onFocus: () => void;
  onEmpty: () => void;
}) {
  const [kept, setKept] = useState<readonly ContentItem[]>([]);
  const [view, setView] = useState(stageSize);
  useEffect(() => onStageSize(() => setView(stageSize())), []);
  useEffect(() => {
    if (content.length === 0) return;
    setKept((all) => content.reduce(showItem, all));
    onFocus();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- new content only
  }, [content]);
  if (kept.length === 0) return null;
  return (
    <MediaCard
      kept={kept}
      centred={centred}
      panels={panels}
      floor={wordsAt(view)}
      view={view}
      z={z}
      onFocus={onFocus}
      onShow={(item) => setKept((all) => showItem(all, item))}
      onClose={(item) => {
        const left = kept.filter((k) => k.id !== item.id);
        setKept(left);
        if (left.length === 0) onEmpty();
      }}
    />
  );
}
