export const localModels = {
  title: 'Mga lokal na model',
  hint: 'Mga server na pinapatakbo mo sa PC na ito. Walang key na kailangan: direkta silang kinakausap ni Regent.',
  noKey: 'Hindi kailangan ng key',
  baseUrlLabel: 'Base URL',
  save: 'I-save',
  add: 'Idagdag',
  added: 'Naidagdag',
  refresh: 'Tingnan ulit',
  steps: [
    'Kunin ang Ollama at buksan ito. Libre ito.',
    'Pumili ng model sa window nito at sumulat nang isang beses. Kusa na itong mada-download.',
    'Bumalik dito at pindutin ang “Tingnan ulit”, saka “Idagdag”.',
  ],
  getOllama: 'Kunin ang Ollama',
  others: 'Iba pang server',
  badAddress: 'Hindi tama ang address na ito. Ganito ang itsura: http://localhost:11434',
  checking: 'Tinitingnan…',
  addOption: (label: string): string => `${label} · idagdag`,
  notRunning: (name: string, url: string, start: string): string =>
    `Hindi tumatakbo ang ${name} sa ${url}. Simulan ito gamit ang \`${start}\`.`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `Tumatakbo ang ${name} pero wala itong iniuulat na model. Mag-load ng isa, tapos tingnan ulit.`
      : `Tumatakbo ang ${name} pero wala pa itong model. Kumuha ng isa: \`${load}\`.`,
  models: (n: number): string => `${n} model`,
  keys: {
    looksLike: (shape: string): string => `Ganito ang itsura: ${shape}`,
    getKey: 'Kumuha ng key',
    noPrefix: 'Walang tiyak na simula',
    local: 'Kung naglagay ka lang ng key sa sarili mong server. Karamihan ay hindi nangangailangan.',
    notes: {
      OLLAMA_API_KEY: 'Para lang sa cloud service ng Ollama (ollama.com). Hindi kailangan ng key ang lokal na Ollama sa PC na ito.',
      HIGGSFIELD_API_KEY: 'Dalawang bahagi na may tutuldok sa pagitan: ang key ID, tapos ang secret na kasama nito.',
    } as Record<string, string>,
  },
} as const;
