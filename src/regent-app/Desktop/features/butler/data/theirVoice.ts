// Whether a voice in the room is the caller's, by how loud it is on the whole:
// single frames of a television get through. The log keeps why, in numbers.
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { canBeThem, voiceLevel } from '../domain/loudness';
import { voiceGate } from '../domain/vad';
import type { LoopState } from './loopState';

export type Theirs = (frames: Float32Array[]) => boolean;

export function theirVoice(s: LoopState): Theirs {
  return (frames) => {
    const level = voiceLevel(frames, voiceGate(s.noiseFloor));
    const them = canBeThem(level, s.userLevel);
    const loud = s.userLevel === 0 ? 'nothing to compare with' : `${Math.round((level / s.userLevel) * 100)}% as loud as them`;
    const message = `a voice while he ${s.replyAudible ? 'spoke' : 'thought'}: ${loud}, ${them ? 'taken for them' : 'left out'} (level ${level.toFixed(4)}, room ${s.noiseFloor.toFixed(4)})`;
    void deaconRequest('logs.note', { place: 'call', kind: 'note', message }).catch(() => undefined);
    return them;
  };
}

/** A held question is theirs for certain, so it tells how loud they are. */
export function learnFrom(s: LoopState, frames: Float32Array[]): void {
  s.userLevel = voiceLevel(frames, voiceGate(s.noiseFloor)) || s.userLevel;
}
