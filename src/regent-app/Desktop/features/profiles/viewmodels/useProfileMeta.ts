'use client';
// What all profiles share, for the line under the deck: the model in use
// (model.get) and how many skills there are (skills.list, without the archived).
import { useEffect, useState } from 'react';
import { deaconRead, deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';

export interface ProfileMetaState {
  readonly model?: string;
  readonly skillCount?: number;
}

function readModel(raw: unknown): string | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined;
  const v = raw as Record<string, unknown>;
  return typeof v.model === 'string' && v.model !== '' ? v.model : undefined;
}

function countActiveSkills(raw: unknown): number | undefined {
  if (!Array.isArray(raw)) return undefined;
  return raw.filter((row) => {
    if (typeof row !== 'object' || row === null) return true;
    return (row as Record<string, unknown>).archived !== true;
  }).length;
}

export function useProfileMeta(): ProfileMetaState {
  const [model, setModel] = useState<string>();
  const [skillCount, setSkillCount] = useState<number>();

  useEffect(() => {
    if (!isTauri()) return;
    const stop = [
      deaconRead('model.get', {}, (r) => r.ok && setModel(readModel(r.value)), deaconRequestRetry),
      deaconRead(
        'skills.list',
        { include_archived: true },
        (r) => r.ok && setSkillCount(countActiveSkills(r.value)),
        deaconRequestRetry,
      ),
    ];
    return () => stop.forEach((end) => end());
  }, []);

  return { model, skillCount };
}
