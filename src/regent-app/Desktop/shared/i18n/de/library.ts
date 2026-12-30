const num = (n: number) => n.toLocaleString('de');
const many = (n: number, one: string, more: string) => `${num(n)} ${n === 1 ? one : more}`;
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} Bytes` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1).replace('.', ',')} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${many(pages, 'Seite', 'Seiten')}, ${many(links, 'Verbindung', 'Verbindungen')}, aus ${many(sources, 'Quelle', 'Quellen')}`,
    empty: 'Deine Bibliothek ist leer',
    emptyHint: 'Füge eine Datei oder eine Webseite hinzu. Regent schreibt verbundene Seiten darüber und nennt zu jeder Zeile die Quelle.',
    error: 'Die Bibliothek ließ sich nicht laden',
    canvasLabel: (pages: number) =>
      `Karte mit ${many(pages, 'Seite', 'Seiten')}. Pfeiltasten verschieben sie, Plus und Minus zoomen, 0 zeigt alles. Nutze die Suche, um eine Seite zu öffnen.`,
    search: { label: 'Bibliothek durchsuchen', none: 'Keine Seite passt' },
    panel: { label: 'Zur Seite', noLinks: 'Noch mit keiner Seite verbunden' },
  },
  openFolder: 'Ordner öffnen',
  yours: 'Von dir geschrieben',
  add: {
    open: 'Datei oder Link',
    title: 'Zur Bibliothek hinzufügen',
    label: 'Pfad einer Datei oder eine Webadresse',
    placeholder: 'Pfad oder Webadresse einfügen',
    next: 'Weiter',
    choose: 'Datei wählen…',
    fileTypes: 'Dokumente',
    drop: 'Oder leg eine Datei auf dieser Seite ab.',
    dropping: 'Ablegen, um sie der Bibliothek hinzuzufügen',
    one: 'Bitte nacheinander: Leg die nächste Datei ab, wenn diese drin ist.',
    checking: (name: string) => `Liest ${name} auf diesem Computer…`,
    price: (name: string, bytes: number) => `${name}, ${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} liest etwa ${num(reads)} Tokens und schreibt bis zu ${num(writes)}. Bisher wurde nichts gesendet.`,
    yes: 'Hinzufügen',
    cancel: 'Abbrechen',
    adding: (name: string) => `Schreibt Seiten über ${name}. Das kann ein paar Minuten dauern.`,
    already: (name: string) => `${name} ist schon in der Bibliothek.`,
    added: (name: string, pages: number) => `${name} hinzugefügt: ${many(pages, 'Seite', 'Seiten')}.`,
  },
  check: {
    open: 'Prüfen',
    title: 'Prüfung der Seiten',
    checking: 'Die Seiten werden durchgesehen…',
    none: 'Keine kaputten Links, verlorenen Quellen oder Seiten ohne Verbindung.',
    found: (n: number) => many(n, 'Stelle zum Ansehen', 'Stellen zum Ansehen'),
    deep: 'Widersprüche suchen',
    yes: 'Seiten vergleichen',
    comparing: 'Die Seiten werden verglichen. Das kann ein paar Minuten dauern. Bleib hier, um die Antwort zu sehen.',
    noConflicts: 'Das Modell hat keine Widersprüche gefunden.',
  },
} as const;
