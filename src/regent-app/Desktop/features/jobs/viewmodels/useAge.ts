'use client';
// How long a job has run: seconds since its `createdAt` (epoch seconds),
// ticking once a second. Shared by the job card and the agent map.
import { useEffect, useState } from 'react';

export function useAge(createdAt: number): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(id);
  }, []);
  return createdAt > 0 ? now / 1000 - createdAt : 0;
}
