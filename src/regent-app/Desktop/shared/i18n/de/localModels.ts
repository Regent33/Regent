export const localModels = {
  title: 'Lokale Modelle',
  hint: 'Server, die du auf diesem PC betreibst. Kein Schlüssel nötig: Regent spricht direkt mit ihnen.',
  noKey: 'Ohne Schlüssel',
  baseUrlLabel: 'Basis-URL',
  save: 'Speichern',
  add: 'Hinzufügen',
  added: 'Hinzugefügt',
  refresh: 'Neu prüfen',
  steps: [
    'Hol dir Ollama und öffne es. Es ist kostenlos.',
    'Wähle in seinem Fenster ein Modell und schreib ihm einmal. Dann lädt es sich von selbst herunter.',
    'Komm hierher zurück und drücke „Neu prüfen“, dann „Hinzufügen“.',
  ],
  getOllama: 'Ollama holen',
  others: 'Andere Server',
  badAddress: 'Diese Adresse stimmt nicht. Sie sieht so aus: http://localhost:11434',
  checking: 'Prüft…',
  addOption: (label: string): string => `${label} · hinzufügen`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} läuft nicht unter ${url}. Starte es mit \`${start}\`.`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} läuft, meldet aber keine Modelle. Lade eins und prüfe dann neu.`
      : `${name} läuft, hat aber noch keine Modelle. Hol dir eins: \`${load}\`.`,
  models: (n: number): string => (n === 1 ? '1 Modell' : `${n} Modelle`),
  keys: {
    looksLike: (shape: string): string => `Sieht aus wie ${shape}`,
    getKey: 'Schlüssel holen',
    noPrefix: 'Kein fester Anfang',
    local: 'Nur, wenn dein eigener Server einen Schlüssel verlangt. Die meisten brauchen keinen.',
    notes: {
      OLLAMA_API_KEY: 'Nur für den Cloud-Dienst von Ollama (ollama.com). Das lokale Ollama auf diesem PC braucht keinen Schlüssel.',
      HIGGSFIELD_API_KEY: 'Zwei Teile mit einem Doppelpunkt dazwischen: die Schlüssel-ID, dann das Geheimnis, das dazugehört.',
    } as Record<string, string>,
  },
} as const;
