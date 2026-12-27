import { describe, expect, test } from 'bun:test';
import { type CompanionState, IDLE, companionSinks } from './companionSinks';

function harness(asked: boolean[], onCard?: (up: boolean) => void) {
  let state: CompanionState = { ...IDLE, phase: 'speaking', caption: 'old answer', heard: 'old question' };
  const setState = (next: CompanionState | ((s: CompanionState) => CompanionState)) => {
    state = typeof next === 'function' ? next(state) : next;
  };
  const session = new AbortController();
  const sinks = companionSinks(session, setState, () => asked.shift() ?? false, onCard);
  return { sinks, session, get: () => state };
}

const allow = { id: 'approve-1', questions: [{ id: 'allow', prompt: 'Allow it?', kind: 'confirm' as const }] };

describe('Regent anywhere sinks', () => {
  test('a new turn starts from a clean pill', () => {
    const h = harness([]);
    h.sinks.setPhase('thinking');
    expect(h.get()).toMatchObject({ phase: 'thinking', caption: '', heard: '', spec: null, error: null });
  });

  test('a turn that ends with an answer keeps it up and waits', () => {
    const h = harness([true]);
    h.sinks.setPhase('listening');
    expect(h.get()).toMatchObject({ phase: 'following', caption: 'old answer', error: null });
  });

  test('an asked turn that heard nothing says so; overheard noise passes silently', () => {
    const asked = harness([true]);
    asked.sinks.setPhase('thinking');
    asked.sinks.setPhase('listening');
    expect(asked.get().error).toContain("Didn't catch that");

    const overheard = harness([false]);
    overheard.sinks.setPhase('thinking');
    overheard.sinks.setPhase('listening');
    expect(overheard.get()).toMatchObject({ phase: 'following', error: null });
  });

  test('after Esc, a late report never brings the pill back', () => {
    const h = harness([]);
    h.session.abort();
    h.sinks.setPhase('listening');
    h.sinks.setReply('late words');
    expect(h.get()).toMatchObject({ phase: 'speaking', caption: 'old answer' });
  });

  test('the words show as they are said, not as they stream (2026-10-20)', () => {
    const h = harness([]);
    h.sinks.setPhase('thinking');
    h.sinks.setReply('Fractions compare by cross-multiplying. ```json\n{"type":"fraction"');
    expect(h.get().caption).toBe(''); // streamed, not yet said
    h.sinks.setSpoken?.('Fractions compare by cross-multiplying.');
    expect(h.get().caption).toBe('Fractions compare by cross-multiplying.');
    h.session.abort();
    h.sinks.setSpoken?.('late');
    expect(h.get().caption).toBe('Fractions compare by cross-multiplying.');
  });

  test('a waiting question shows, and the next turn clears it', () => {
    const h = harness([]);
    const card = { id: 'approve-1', questions: [{ id: 'allow', prompt: 'Allow it?', kind: 'confirm' as const }] };
    h.sinks.setQuestion(card);
    expect(h.get().question).toEqual(card);
    h.sinks.setPhase('thinking');
    expect(h.get().question).toBeNull();
  });

  // A7: the card flag stayed up after its card was gone, and Ctrl + Alt did
  // nothing until another card was answered.
  test('a_timed_out_card_lets_ctrl_alt_work_again', () => {
    const card: boolean[] = [];
    const h = harness([true], (up) => card.push(up));
    h.sinks.setQuestion(allow);
    // Nobody answered: the deacon gave up and the paused turn ran on and ended.
    h.sinks.setPhase('listening');
    expect(card).toEqual([true, false]);
    expect(h.get().question).toBeNull();
  });

  test('a_cancelled_card_lets_ctrl_alt_work_again', () => {
    const card: boolean[] = [];
    const h = harness([], (up) => card.push(up));
    h.sinks.setQuestion(allow);
    // A new turn cut the waiting one off.
    h.sinks.setPhase('thinking');
    expect(card).toEqual([true, false]);
  });

  test('an_answered_card_lets_ctrl_alt_work_again', () => {
    const card: boolean[] = [];
    const h = harness([], (up) => card.push(up));
    h.sinks.setQuestion(allow);
    h.sinks.setQuestion(null); // answered out loud
    expect(card).toEqual([true, false]);
  });

  test('a_card_from_an_ended_session_never_blocks_the_next', () => {
    const card: boolean[] = [];
    const h = harness([], (up) => card.push(up));
    h.session.abort(); // Esc
    h.sinks.setQuestion(allow); // a late line from the old call
    expect(card).toEqual([]);
  });
});

describe('Regent anywhere shows a picture', () => {
  const ant = { id: 'https://x.org/ant.jpg', kind: 'image' as const, url: 'https://x.org/ant.jpg', title: 'Ant', host: 'x.org' };

  test('it is the answer: it stays up, and the next question clears it', () => {
    const h = harness([true]);
    h.sinks.setPhase('thinking');
    h.sinks.setMedia?.(ant);
    h.sinks.setPhase('listening');
    expect(h.get()).toMatchObject({ phase: 'following', media: ant, error: null });
    h.sinks.setPhase('thinking');
    expect(h.get().media).toBeNull();
  });
});
