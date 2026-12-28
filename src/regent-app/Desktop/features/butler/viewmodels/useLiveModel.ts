import { useSyncExternalStore } from 'react';
import { liveModel, watchLiveModel } from '../data/speechClient';

export function useLiveModel() {
  return useSyncExternalStore(watchLiveModel, liveModel);
}
