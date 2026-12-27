// Turns that want speech and never a picture: greetings, thanks, sign-offs.
// Greetings / small talk collide with the explainer cues below ("how are you"
// trips "how are…"), but they want plain speech, not a diagram. The OBJECT
// disambiguates: "how are YOU / things / everyone" is a greeting; "how are these
// RELATED" is a real ask — so only the greeting objects short-circuit, and the
// `^` anchor keeps a greeting buried mid-request from suppressing it.
const SMALL_TALK =
  /^(?:hi|hey+|hello|yo|hiya|howdy|sup|what'?s up|wassup|greetings|good (?:morning|afternoon|evening|day)|how (?:are|is|r) (?:you|u|ya|things|it going|everyone|everything)|how (?:you|ya|u) (?:doing|been)|how'?s it going|how do you do|how have you been|nice to (?:meet|see) you|long time no see)\b/i;

/** Regent's name used to address it, as speech-to-text hears it too ("hey,
 * what's up, Regents", "…up region", "…up Regette", all live 2026-10-20). */
const ADDRESS = /^(?:regent'?s?|region|regette|reagent)\b[\s,.!?-]*/i;

/** Greetings and pleasantries: they want speech, not a picture. Exported so
 * the sinks can veto a spec the MODEL volunteered for a turn like that. */
export function isSmallTalk(heard: string): boolean {
  // "Hey Regent, how are you doing?" kept the name after the greeting was
  // peeled, so it read as a real request, its "how are" as an explainer cue,
  // and the reply came back as its sentences in boxes (owner, 2026-10-20).
  let said = heard.trim().replace(ADDRESS, '');
  // Bounded loop, not recursion: this runs on raw ASR text, and peeling one
  // greeting per call made a pathological "hi there, hi there, …" quadratic —
  // 9s of main thread at 12k tokens, and a stack overflow past ~20k. Nobody
  // greets four times and then asks a question, so four peels is the whole
  // useful range.
  for (let peel = 0; peel < 4; peel += 1) {
    if (!SMALL_TALK.test(said)) return false;
    // A greeting is small talk only when nothing substantive follows it. The
    // `^` anchor alone made "hey, explain the history of Rome" small talk, and
    // callers read that as "this turn wants speech" — the model's own spec was
    // vetoed (butlerSinks.ts:158), the last-resort visual never ran
    // (butlerSinks.ts:187), and the filler cue was suppressed too. Callers
    // address this surface as "hey Regent, ...", so a greeting-prefixed real
    // request is the COMMON spoken shape, not the edge case.
    //
    // "there" belongs to the greeting it follows ("hey there"), but SMALL_TALK
    // matches only the greeting token, so it would otherwise count as the first
    // word of a "real request".
    const rest = said
      .replace(SMALL_TALK, '')
      .replace(/^[\s,.!?-]+/, '')
      .replace(/^there\b[\s,.!?-]*/i, '')
      .replace(ADDRESS, '');
    // `replace` strips only the FIRST matching alternative, so "hey, how are
    // you" leaves "how are you" — three words, which a bare word-count test
    // calls a real request. That is the most common voice opener there is. So
    // peel and re-test: a greeting's remainder is very often another greeting.
    if (rest === '') return true;
    if (rest.split(/\s+/).filter(Boolean).length <= 2) return true;
    if (isPleasantry(rest)) return true;
    if (rest === said) return false;
    said = rest;
  }
  return false;
}

/** "…and how are you today?", "what about you": small talk's question back,
 * wherever in the turn it stands. */
const ASKED_BACK =
  /\b(?:how|what) (?:are|r|is|about|have) (?:you|u|ya|yourself|things|everything|it going|your (?:day|night|morning|evening|week|weekend))\b(?: (?:doing|going|been|today|tonight|now)\b)*/gi;

/** Words a turn made ENTIRELY of pleasantries can be built from. */
const PLEASANTRY_WORDS =
  /^(?:i|m|im|am|doing|feeling|pretty|just|not|bad|too|also|well|and|today|hi|hey|hello|regent|ok|okay|alright|cool|nice|great|perfect|awesome|lovely|thanks|thank|you|ty|got|it|understood|makes|sense|never|mind|nvm|bye|goodbye|see|ya|later|good|night|that|s|all|is|much|lot|so|very|again|no|problem|yeah|yep|yes|sure|right|fine|helpful|appreciate|cheers)$/;

/** True when the whole utterance is thanks or a sign-off — "okay, thank you.
 * Thank you", "got it, cheers".
 *
 * Field report, with screenshots: closing a call produced a flowchart reading
 * "You're welcome" → "Glad that helped" → "If anything else comes up". A model
 * will happily volunteer a spec for a turn like that, and nothing checked
 * whether the TURN deserved a picture before putting it on the stage.
 *
 * Every word must be a pleasantry, so "great, now explain the stages" is not
 * one — a prefix match on "great" would have swallowed a real request. Bounded
 * in length because a long message containing only these words is a sentence
 * doing something else. */
export function isPleasantry(heard: string): boolean {
  const said = heard.replace(ASKED_BACK, ' ');
  const words = said
    .toLowerCase()
    .replace(/[^a-z\s]/g, ' ')
    .split(/\s+/)
    .filter(Boolean);
  if (words.length === 0) return said !== heard;
  return words.length <= 8 && words.every((w) => PLEASANTRY_WORDS.test(w));
}

/** A turn that wants speech, never a diagram: greetings and sign-offs. */
export function isConversationalTurn(heard: string): boolean {
  return isSmallTalk(heard) || isPleasantry(heard);
}
