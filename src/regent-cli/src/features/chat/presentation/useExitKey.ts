// The way out with Ctrl-C: the first press says so, a second one soon after
// leaves. A single press never quits by accident.
import { useRef, useState } from "react";

const SOON_MS = 1500;

export function useExitKey(exit: () => void): { armed: boolean; press: () => void } {
  const [armed, setArmed] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const press = () => {
    if (armed) return exit();
    setArmed(true);
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => setArmed(false), SOON_MS);
  };
  return { armed, press };
}
