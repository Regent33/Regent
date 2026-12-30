import type { TurnActivity } from '@/shared/state/turnActivity';

export const chatBusy = (localBusy: boolean, activity: TurnActivity): boolean =>
  localBusy || activity === 'running';
