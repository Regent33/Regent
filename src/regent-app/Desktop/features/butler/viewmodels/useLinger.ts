'use client';
// A map or a diagram stays through its fade-out after its turn is over, so the
// paper comes back softly. With reduced motion it is gone at once.
import { useEffect, useState } from 'react';

export function useLinger<T>(value: T | null, ms = 760): T | null {
  const [kept, setKept] = useState(value);
  useEffect(() => {
    if (value !== null) {
      setKept(value);
      return undefined;
    }
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const id = window.setTimeout(() => setKept(null), still ? 0 : ms);
    return () => window.clearTimeout(id);
  }, [value, ms]);
  return value ?? kept;
}
