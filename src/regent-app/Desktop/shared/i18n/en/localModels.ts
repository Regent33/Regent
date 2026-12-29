// Settings: servers you run on this PC (local Ollama, llama.cpp, LM Studio,
// vLLM, LiteLLM), and the API key rows' "what to paste" sub-labels.
export const localModels = {
  title: 'Local models',
  hint: 'Servers you run on this PC. No key needed: Regent talks to them directly.',
  noKey: 'No key needed',
  baseUrlLabel: 'Base URL',
  save: 'Save',
  add: 'Add',
  added: 'Added',
  refresh: 'Check again',
  steps: [
    'Get Ollama and open it. It is free.',
    'Choose a model in its window and write to it once. It then downloads by itself.',
    'Come back here and press “Check again”, then “Add”.',
  ],
  getOllama: 'Get Ollama',
  others: 'Other servers',
  badAddress: 'This address is not right. It looks like this: http://localhost:11434',
  checking: 'Checking…',
  /** The picker's label for a server you run that is not in config yet. */
  addOption: (label: string): string => `${label} · add`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} isn't running at ${url}. Start it with \`${start}\`.`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} is running but reports no models. Load one, then check again.`
      : `${name} is running but has no models yet. Get one: \`${load}\`.`,
  models: (n: number): string => (n === 1 ? '1 model' : `${n} models`),
  keys: {
    looksLike: (shape: string): string => `Looks like ${shape}`,
    getKey: 'Get a key',
    noPrefix: 'No fixed prefix',
    /** The local group's rows: an optional key on a server you run. */
    local: 'Only if you put a key on your own server. Most need none.',
    notes: {
      OLLAMA_API_KEY: "Only for Ollama's cloud service (ollama.com). Local Ollama on this PC needs no key.",
      HIGGSFIELD_API_KEY: 'Two parts with a colon between them: the key ID, then the secret that came with it.',
    } as Record<string, string>,
  },
} as const;
