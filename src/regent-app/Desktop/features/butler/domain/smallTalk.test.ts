// Turns that are only talk: no diagram, whoever offers one.
import { describe, expect, test } from 'bun:test';
import { isConversationalTurn, isSmallTalk } from './smallTalk';
import { expectsVisualExplanation, fallbackPresentSpec } from './visualReady';

// Field report, with screenshots: closing a call drew a flowchart reading
// "You're welcome" -> "Glad that helped" -> "If anything else comes up".
// Nothing asked whether the TURN deserved a picture before staging one.
describe('a turn that is only pleasantries never earns a diagram', () => {
  for (const closing of [
    'Okay, thank you. Thank you',
    'thanks',
    'thank you so much',
    'got it, cheers',
    'alright, that s all',
    'ok bye',
    'perfect, appreciate it',
  ]) {
    test(`"${closing}"`, () => {
      expect(isConversationalTurn(closing)).toBe(true);
    });
  }

  // The guard must not swallow a real request that merely opens politely.
  for (const real of [
    'great, now explain the stages of mitosis',
    'thanks - can you walk me through the water cycle',
    'ok so how did the Japanese and Americans fight in World War II',
    'compare a cat and a dog',
  ]) {
    test(`but not "${real}"`, () => {
      expect(isConversationalTurn(real)).toBe(false);
    });
  }
});

// Field report: "oh" produced a flowchart; a later request that genuinely
// wanted one produced none. Both were this file's predicates, not the model.
describe('a greeting prefix does not disqualify a real request', () => {
  for (const real of [
    'hey, explain the history of the Roman Empire',
    'hi Regent, walk me through how an engine works',
    'hello, compare Ollama and NVIDIA',
    'yo, give me an overview of transformers',
    'good morning, break down the deployment steps',
  ]) {
    test(`"${real}" is a real ask`, () => {
      expect(isConversationalTurn(real)).toBe(false);
      // The filler cue reads the same predicate, so it was suppressed too.
      expect(expectsVisualExplanation(real)).toBe(true);
    });
  }

  // The intersection the first attempt missed: a greeting FOLLOWED BY a
  // pleasantry. `replace` strips only the first alternative, so "hey, how are
  // you" left a three-word remainder and read as a real request — the most
  // common voice opener there is.
  for (const chat of [
    'hey, how are you',
    'hi how are you doing today',
    'hello, how are things going',
    'good morning, how are you today',
    "hey how's it going",
    'hey there, thanks again',
  ]) {
    test(`"${chat}" is a greeting, not a request`, () => {
      expect(isSmallTalk(chat)).toBe(true);
      expect(isConversationalTurn(chat)).toBe(true);
      expect(expectsVisualExplanation(chat)).toBe(false);
    });
  }

  // Owner, 2026-10-20: "Hey Regent, how are you doing?" drew its reply as a
  // flowchart. The name after the greeting was never peeled, so "Regent, how
  // are you doing" read as a request, and "how are" as an explainer cue. As
  // speech-to-text hears the name too.
  for (const chat of [
    'Hey Regent, how are you doing?',
    'Regent, how are you?',
    "Hey, what's up, Regents?",
    'hey region how are you doing',
    'hi Regette, how have you been',
  ]) {
    test(`"${chat}" is a greeting to Regent`, () => {
      expect(isConversationalTurn(chat)).toBe(true);
      expect(expectsVisualExplanation(chat)).toBe(false);
      expect(fallbackPresentSpec(chat, "Hey Rainer! I'm doing great, thanks. How about you?")).toBeNull();
    });
  }
  // ...and naming Regent never hides a real ask.
  for (const real of ['Hey Regent, how are these related?', 'Regent, explain how vaccines work']) {
    test(`"${real}" is still a request`, () => {
      expect(isConversationalTurn(real)).toBe(false);
      expect(expectsVisualExplanation(real)).toBe(true);
    });
  }

  // Pins the behavior the fix must not break: a bare greeting is still speech.
  for (const chat of ['hey there', 'hi Regent', 'how are you doing today', 'hello']) {
    test(`"${chat}" is still conversational`, () => {
      expect(isConversationalTurn(chat)).toBe(true);
    });
  }
});

// Owner, 2026-12-26: "when I just said hi, it showed me a diagram". The answer
// to "how are you" is small talk too, wherever its "how are you" stands.
describe('small talk that does not open with a greeting', () => {
  for (const chat of [
    "I'm good, how are you?",
    'Good, how are you?',
    'Not bad, how about you?',
    "I'm doing great, and how are you today?",
    'pretty good, how is your day going',
    'yeah I am fine thanks, what about you',
  ]) {
    test(`"${chat}"`, () => {
      expect(isConversationalTurn(chat)).toBe(true);
      expect(fallbackPresentSpec(chat, "I'm doing great, thanks. What can I help you with today?")).toBeNull();
    });
  }
  test('a question about Regent is a talk, so its answer is never drawn in boxes', () => {
    for (const chat of ['why are you so slow', 'how is your voice different now', 'What are you doing?'])
      expect(fallbackPresentSpec(chat, 'I was thinking. That took a while. I am ready now.')).toBeNull();
  });
  test('asking Regent to explain is still asking', () => {
    for (const real of ['can you explain how rain forms', 'could you walk me through the water cycle', 'I am good. Explain how rain forms'])
      expect(fallbackPresentSpec(real, 'Water evaporates. Clouds form. Rain falls.')).not.toBeNull();
  });
});

// isSmallTalk runs on raw ASR text. Peeling one greeting per call was
// quadratic and overflowed the stack past ~20k tokens, so the peel is bounded.
describe('greeting peeling is bounded', () => {
  test('a pathological greeting run stays fast and terminates', () => {
    const started = performance.now();
    expect(isSmallTalk('hi there, '.repeat(20_000))).toBe(false);
    expect(performance.now() - started).toBeLessThan(500);
  });
});
