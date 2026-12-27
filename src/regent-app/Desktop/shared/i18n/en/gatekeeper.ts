// Settings → API Keys → Gatekeeper layer copy. Split from settings.ts for the
// file-size rule; composed back in as settings.apiKeys.gatekeeper.
export const gatekeeperKeys = {
  note: 'Jev answers quick yes/no and pick-one questions so Regent can act faster. The OpenRouter key is optional: without it, your OpenRouter key from LLM providers is used. It stays off until you turn it on in Settings → Gatekeeper (Jev).',
  local: 'This computer',
  localAbout:
    'A model you run yourself, for example with Ollama or LM Studio. Nothing leaves this computer and it costs nothing. A small model is enough.',
  localModel: 'Model on this computer',
  localPick: 'Pick a model. The ones installed here are in the list.',
  localStopped:
    'No model server answers at {url}. Start Ollama or LM Studio, then open this page again.',
  localNone:
    'The model server runs but has no models yet. Get one first, for example with “ollama pull qwen3:1.7b”.',
  localHostHint:
    'Empty uses {default}. Only addresses on this computer. LM Studio: http://localhost:1234/v1',
  primary: 'Provider',
  standby: 'Backup provider',
  none: 'None',
  model: '{route} model',
  noKey: 'No key set for this provider yet.',
  invalid:
    'The Gatekeeper settings in config.yaml are invalid ({why}), so it is off. Fix them, or run “regent config unset gatekeeper” in a terminal.',
  apply: 'Apply',
  advanced: '{route}: custom host (advanced)',
  baseUrl: 'Base URL',
  baseUrlHint: 'Empty uses {default}. HTTPS only (or http to this computer). Type “default” to reset.',
  test: 'Test connection',
  testHint: 'Sends one made-up sentence, none of your data, and reports what answered.',
  testButton: 'Test',
  testing: 'Testing…',
  testOk: '{route} answered as {model} in {ms} ms',
  testFailed: 'Test failed: {why}',
  reasons: {
    no_key: 'No Jev key set. Add the TypeSafe key or an OpenRouter key above.',
    breaker: 'Every route is paused after recent failures. Try again in a minute.',
    busy: 'Jev asked Regent to slow down. Try again shortly.',
    timeout: 'No answer in time.',
    budget: "Today's Gatekeeper budget is spent.",
    rate_limit: "Regent's own per-minute limit was reached.",
    off: 'REGENT_GATEKEEPER=off is set on this computer.',
  },
} as const;

// Settings → Gatekeeper: the modes, their consent notice, health and recent
// decisions. Composed in as settings.gatekeeper.
export const gatekeeperPanel = {
  title: 'Gatekeeper (Jev)',
  description:
    'Jev, a fast decision model, says which tools a question needs while Regent is already working on it. You can also set this with “regent gatekeeper” in a terminal.',
  modeLabel: 'Use Jev',
  voiceAbout:
    'Can load the tools a question needs sooner, in Butler and Regent anywhere. Off until you turn it on. Not used with Live AI models.',
  voiceOpen: 'Configure Jev',
  modes: {
    off: { name: 'Off', about: 'Nothing is sent to Jev.' },
    shadow: {
      name: 'Watch',
      about: 'Jev is asked about each question and its answers are recorded. Regent works exactly as before.',
    },
    on: {
      name: 'On',
      about: 'When Jev says a question needs a tool that is not loaded yet, Regent loads it at once.',
    },
  },
  callsLabel: 'Use it on calls',
  callsAbout: 'Butler and Regent anywhere. The start of each question you ask there goes to Jev too.',
  callsNeedMode: 'Butler and Regent anywhere. Pick Watch or On first.',
  consentTitle: 'Before you turn it on',
  agree: 'Agree and turn it on',
  cancel: 'Not now',
  whereTitle: 'Where Jev runs',
  healthTitle: 'Health',
  route: 'Route',
  noKey: 'No key yet, add one in API keys',
  here: 'It runs on this computer, so nothing leaves it.',
  noModel: 'No model yet, pick one above',
  paused: 'Paused after failures',
  today: 'Today',
  todayLine: '{decisions} decisions, {fallbacks} fell back.{speed} {spend} spent.',
  typically: ' Typically {ms} ms.',
  spent: '{spent} of {budget}',
  recentTitle: 'Recent decisions',
  recentNone: 'None yet. Pick Watch or On, then ask Regent anything.',
  refresh: 'Refresh',
  fellBack: 'fell back ({why})',
  late: 'answered, too late to use',
  answered: 'answered',
  killSwitch: 'REGENT_GATEKEEPER=off is set on this computer, so it stays off.',
  drift: 'Jev answered as {model}, not the pinned version.',
  speed:
    'Regent never waits for Jev. A question that needs an extra tool (weather, reminders, documents) skips one step; every other question takes as long as before.',
} as const;
