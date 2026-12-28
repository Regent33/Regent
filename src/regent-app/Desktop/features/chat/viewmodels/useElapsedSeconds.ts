// Ticking elapsed-seconds counter for the composer's activity timer — counts
// up from when it `began` while `active` is true (turn activity === 'running'), resets to
// undefined once it goes false.
import { useEffect, useState } from 'react';

export function useElapsedSeconds(active: boolean, began: () => number): number | undefined {
  const [seconds, setSeconds] = useState<number | undefined>(undefined);

  useEffect(() => {
    if (!active) {
      setSeconds(undefined);
      return;
    }
    const count = () => setSeconds(Math.floor((Date.now() - began()) / 1000));
    count();
    const id = setInterval(count, 1000);
    return () => clearInterval(id);
    // `began` is read at each tick; a new function each time changes nothing.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [active]);

  return seconds;
}
