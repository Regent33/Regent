// Which words of a sentence name a place on the map: "where is Japan right now?" -> Japan.
// Cue words that clearly signal a LOCATION query (not an explanation). Kept
// tight: ambiguous verbs like "show me" / "find" / "go to" are excluded because
// "show me how X works" / "find my file" / "go to sleep" are not map asks. The
// "show … on the map" case has its own pattern below (it needs the map suffix).
// "where" requires its verb ("where is/are/'s") — bare "where" matched
// conversational filler ("where do we start", "that's where it gets fun").
const CUES =
  'where(?:\'s| is| are|\'re)|map(?:s)? of|locate|navigate to|directions?(?: to)?|take me to|how far (?:is|to)|route to|fly(?:ing)? to|flights? to|driv(?:e|ing) to|capital of|weather (?:in|at|for)';

// A place-shaped span: starts with a letter, runs through words/spaces and the
// light punctuation place names carry (Ā, hyphen, apostrophe, comma, dot).
const SPAN = '([\\p{L}][\\p{L}\\s.\'\\-,]{1,58}?)';
const CUE_RE = new RegExp(`\\b(?:${CUES})\\s+${SPAN}(?=[?.!,;]|\\s+(?:and|on|in|for|to|please|now)\\b|$)`, 'giu');
// "where is Rizal Park in Manila": there is more than one, so say which.
const WHERE_IN_RE = /\bwhere(?:'s| is| are|'re)\s+([\p{L}][\p{L}\s.'\-]{1,48}?)\s+in\s+([\p{L}][\p{L}\s.'\-]{1,40}?)(?=[?.!,;]|$)/giu;
// "show/pull up/put X on the map" — the map suffix is what makes it a location ask.
const SHOW_MAP_RE = /(?:show(?: me)?|pull up|put|display)\s+(.{2,60}?)\s+on (?:the |a )?maps?\b/giu;
// "where <SUBJECT> is [in/at/near <PLACE>]" — the subject sits BETWEEN 'where'
// and 'is', which the adjacent "where is" cue above misses. This is the natural
// spoken form ("where the Tesla factory is in China"); we take the subject, and
// when a trailing place is named, the more specific "<subject> <place>" too.
const WHERE_SUBJECT_RE =
  /\bwhere\s+([\p{L}][\p{L}\s.'\-]{1,48}?)\s+(?:is|are|'s|'re)\b(?:\s+(?:in|on|at|near)\s+([\p{L}][\p{L}\s.'\-]{1,40}?))?(?=[?.!,;]|\s|$)/giu;

// Once the map ALREADY holds the stage the conversation is demonstrably about
// places, so follow-ups drop the explicit cue: "what about Tokyo", "now
// Japan", "and Rome?". None of these is trustworthy in open conversation —
// which is exactly why they are opt-in, requested only while the map is up
// (see `followUp`). Without them the globe stayed pinned to the FIRST place
// for the rest of the call: the reported "I want to search another place and
// it doesn't move". Every candidate is still geocode-gated afterwards.
const FOLLOW_CUES =
  'what about|how about|what of|and|now|then|next|also|search(?: for)?|look up|find|go to|show me|pull up|zoom (?:to|in on|into)|move to|switch to|jump to';
const FOLLOW_RE = new RegExp(
  `\\b(?:${FOLLOW_CUES})\\s+${SPAN}(?=[?.!,;]|\\s+(?:and|on|in|for|to|please|now)\\b|$)`,
  'giu',
);

// Words a cue can capture but that are never places — question words (a common
// trap: "how"/"what" geocode to obscure towns) and filler.
const STOP = new Set([
  'i', 'the', 'a', 'an', 'no', 'yes', 'ok', 'okay', 'so', 'well', 'hey', 'hi',
  'regent', 'got', 'it', 'sure', 'right', 'now', 'here', 'there', 'this', 'that',
  'them', 'my file', 'my files', 'my stuff',
  'how', 'why', 'what', 'when', 'who', 'which', 'whom', 'whose', 'that one',
]);

// A follow-up cue is loose enough to swallow a whole instruction ("and how
// does it work", "now explain the Krebs cycle"). The geocode gate would drop
// those, but the SYNC `hasPlaceCandidate` has no such backstop and decides
// whether a place ask owns the stage — so a diagram question asked while the
// map is up would wrongly hold the globe. A follow-up span must therefore
// look like a NAME: short, and not opening with a question word, pronoun,
// auxiliary, or request verb.
const FOLLOW_MAX_WORDS = 4;
const NON_PLACE_HEAD = new Set([
  'how', 'why', 'what', 'when', 'who', 'which', 'whose', 'that', 'this', 'it', 'they', 'we',
  'you', 'he', 'she', 'i', 'is', 'are', 'was', 'were', 'do', 'does', 'did', 'can', 'could',
  'should', 'would', 'will', 'about', 'if', 'not', 'much', 'many', 'more', 'again', 'else',
  'explain', 'tell', 'describe', 'compare', 'summarize', 'summarise', 'list', 'draw', 'make',
  'create', 'write', 'give', 'help', 'teach', 'define', 'calculate', 'translate', 'remind',
  'open', 'play', 'send', 'check', 'read', 'build', 'fix', 'add', 'change', 'set', 'stop',
]);

// "Where is Japan right now", "where's Japan at", "where in the world is Japan":
// words around a place, not its name. "Japan right" is a real, tiny place.
const ASIDE_RE = /\b(where(?:'s|'re)?)\s+(?:exactly|precisely|actually|in the (?:whole )?world|on earth)\b/giu;
const TAIL_RE =
  /\s+(?:is|are|right|now|at|at the moment|these days|located|situated|found|exactly|precisely|actually|currently|today|again|please|though|anyway|then)$/iu;

/** A follow-up capture that plausibly names a place rather than a request. */
function looksLikeName(span: string): boolean {
  const words = span.trim().replace(/^(?:the|a|an)\s+/i, '').split(/\s+/);
  const head = words[0]?.toLowerCase();
  return words.length <= FOLLOW_MAX_WORDS && head !== undefined && !NON_PLACE_HEAD.has(head);
}

/** Pull candidate place phrases — ONLY from an explicit location cue ("where is
 * X", "X on the map", "directions to X"…). A bare proper noun in an explanation
 * ("the history of Rome") or an ambiguous verb ("show me how…") is deliberately
 * NOT a candidate, so explaining a topic never hijacks the globe. Each candidate
 * is still geocode-checked before anything opens. */
export function placeCandidates(heard: string, followUp = false): string[] {
  const text = heard.replace(ASIDE_RE, '$1');
  const out = new Set<string>();
  const add = (raw: string | undefined) => {
    // Strip a leading article — "the Eiffel Tower" geocodes to a US replica,
    // "Eiffel Tower" to Paris; the article measurably changes the ranking.
    let c = raw
      ?.trim()
      .replace(/[?.!,;]+$/, '')
      .replace(/^(?:where\s+)?(?:(?:the|a|an)\s+)?/i, '')
      .trim();
    while (c && TAIL_RE.test(c)) c = c.replace(TAIL_RE, '').trim();
    if (c && c.length >= 2 && !STOP.has(c.toLowerCase())) out.add(c);
  };
  for (const m of text.matchAll(WHERE_IN_RE)) add(`${m[1]}, ${m[2]}`);
  for (const m of text.matchAll(CUE_RE)) add(m[1]);
  for (const m of text.matchAll(SHOW_MAP_RE)) add(m[1]);
  for (const m of text.matchAll(WHERE_SUBJECT_RE)) {
    // "where IS X is in Y" (a repeated "is" right after "where") lets the
    // non-greedy subject capture swallow that first "is" as its own first
    // word ("is tesla factory" instead of "tesla factory") — strip it back
    // off, the same way a leading article gets stripped above.
    const subject = m[1].replace(/^(?:is|are|was|were)\s+/i, '');
    // Join subject+place with a comma, not a bare space: Nominatim reads
    // "tesla factory, china" as containment (factory IN China) but
    // "tesla factory china" as three loose keywords, which let "Tesla" (the
    // company, HQ'd in the US) outrank the actual Shanghai gigafactory.
    add(m[2] ? `${subject}, ${m[2]}` : subject); // "<subject>, <place>" — the sharper hit
    add(subject); // …and the bare subject as a fallback
  }
  if (followUp) {
    for (const m of text.matchAll(FOLLOW_RE)) if (looksLikeName(m[1])) add(m[1]);
  }
  return [...out];
}

/** True if the text has ANY place-shaped candidate — a cheap sync check so the
 * turn router can avoid flipping the globe off while an async lookup is pending. */
export function hasPlaceCandidate(text: string, followUp = false): boolean {
  return placeCandidates(text, followUp).length > 0;
}
