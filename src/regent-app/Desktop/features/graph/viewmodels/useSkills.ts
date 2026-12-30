'use client';
// The skills as `skills.list` answers them, asked for only while `on`. The
// timeline shows its memories without them when the engine doesn't answer.
import { useEffect, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

export function useSkills(on: boolean): unknown {
  const [skills, setSkills] = useState<unknown>();
  useEffect(() => {
    if (!on || !isTauri()) return;
    let alive = true;
    void deaconRequest('skills.list').then((result) => {
      if (alive && result.ok) setSkills(result.value);
    });
    return () => {
      alive = false;
    };
  }, [on]);
  return skills;
}
