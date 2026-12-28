// Where Regent's shades are on the chat box. They sit on its edge while the
// chat is empty, dive behind it when the conversation starts and stay there,
// and climb back out for a new chat. Pure: ComposerShades plays the motion.

export type ShadesStage = 'rising' | 'here' | 'diving' | 'gone';

/** The chat became empty (`fresh`) or not: where the shades head next. */
export function nextStage(stage: ShadesStage, fresh: boolean): ShadesStage {
  if (fresh) return stage === 'gone' || stage === 'diving' ? 'rising' : stage;
  return stage === 'here' || stage === 'rising' ? 'diving' : stage;
}

/** A move finished (or was skipped under reduced motion): where they rest. */
export function settle(stage: ShadesStage): ShadesStage {
  return stage === 'diving' ? 'gone' : stage === 'rising' ? 'here' : stage;
}
