import { describe, expect, test } from 'bun:test';
import { FollowUp, type Heard } from './followUp';

const ROOM = 0.002; // a quiet room
const VOICE = 0.05; // someone talking

function feed(ear: FollowUp, level: number, frames: number, speechLike = true): Heard[] {
  return Array.from({ length: frames }, () => ear.push(level, speechLike));
}

describe('FollowUp', () => {
  test('a spoken question starts, then ends after a pause', () => {
    const ear = new FollowUp();
    expect(feed(ear, ROOM, 30).every((h) => h === 'quiet')).toBe(true);
    const talking = feed(ear, VOICE, 40);
    expect(talking).toContain('start');
    expect(talking.at(-1)).toBe('speaking');
    const pause = feed(ear, ROOM, 30);
    expect(pause.filter((h) => h === 'end')).toHaveLength(1);
    expect(pause.at(-1)).toBe('quiet'); // listening again after it
  });

  test('room tone alone never starts a question', () => {
    const ear = new FollowUp();
    expect(feed(ear, ROOM, 500).every((h) => h === 'quiet')).toBe(true);
  });

  test('loud but not speech-like noise does not start one', () => {
    const ear = new FollowUp();
    feed(ear, ROOM, 30);
    expect(feed(ear, VOICE, 20, false)).not.toContain('start');
  });

  test('a click too short to be a question is dropped, not sent', () => {
    const ear = new FollowUp();
    feed(ear, ROOM, 30);
    const click = [...feed(ear, VOICE, 3), ...feed(ear, ROOM, 60)];
    expect(click).toContain('start');
    expect(click).toContain('dropped');
    expect(click).not.toContain('end');
  });
});
