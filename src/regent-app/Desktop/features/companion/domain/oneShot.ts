// A flag read once: set by one event, taken (and cleared) by the next turn.
// "Was this turn asked?" and "was the screen read for it?" are both this.
export interface OneShot {
  readonly set: () => void;
  /** True once after `set`, then false until set again. */
  readonly take: () => boolean;
  /** What `take` would say now. */
  readonly peek: () => boolean;
}

export function oneShot(): OneShot {
  let on = false;
  return {
    set: () => {
      on = true;
    },
    take: () => {
      const was = on;
      on = false;
      return was;
    },
    peek: () => on,
  };
}
