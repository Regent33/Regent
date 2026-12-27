import { library } from './library';

const many = (n: number, one: string, more: string) => `${n.toLocaleString('de')} ${n === 1 ? one : more}`;

export const graph = {
  graph: {
    title: 'Wissensgraph',
    open: 'Wissensgraph öffnen',
    close: 'Wissensgraph schließen',
    views: { label: 'Was angezeigt wird', memory: 'Erinnerungen', timeline: 'Zeitleiste', library: 'Bibliothek' },
    timeline: {
      label: 'Was Regent gelernt hat, nach Tagen',
      count: (things: number) => `${many(things, 'Sache', 'Sachen')} gelernt`,
      today: 'Heute',
      yesterday: 'Gestern',
    },
    memory: {
      count: (memories: number, links: number) =>
        `${many(memories, 'Erinnerung', 'Erinnerungen')}, ${many(links, 'Verbindung', 'Verbindungen')}`,
      empty: 'Noch keine Erinnerungen',
      emptyHint: 'Erzähl Regent etwas, das er sich merken soll. Es erscheint hier, verbunden mit dem, wozu es gehört.',
      error: 'Der Wissensgraph ließ sich nicht laden',
      canvasLabel: (memories: number) =>
        `Karte mit ${many(memories, 'Erinnerung', 'Erinnerungen')}. Pfeiltasten verschieben sie, Plus und Minus zoomen, 0 zeigt alles. Nutze die Suche, um eine Erinnerung zu öffnen.`,
      search: { label: 'Erinnerungen suchen', none: 'Keine Erinnerung passt' },
      panel: { label: 'Zur Erinnerung', noLinks: 'Noch mit nichts verbunden' },
    },
    library,
    emptyAction: 'Chat starten',
    retry: 'Nochmal',
    zoomIn: 'Größer',
    zoomOut: 'Kleiner',
    fit: 'Alles zeigen',
    kindsLabel: 'Arten von Erinnerungen',
    you: 'Du',
    onlyKind: (kind: string) => `Nur zeigen: ${kind}`,
    kinds: {
      memory: 'Erinnerung',
      user: 'Über dich',
      episode: 'Gespräch',
      entity: 'Person oder Sache',
      fact: 'Tatsache',
      goal: 'Ziel',
      preference: 'Vorliebe',
      habit: 'Gewohnheit',
      constraint: 'Grenze',
      page: 'Seite',
      skill: 'Fähigkeit',
    } as Record<string, string>,
    search: {
      results: 'Suchergebnisse',
      found: (n: number, shown: number) =>
        n > shown ? `Die ersten ${shown} von ${n.toLocaleString('de')} Treffern` : `${n.toLocaleString('de')} Treffer`,
    },
    panel: {
      close: 'Schließen',
      noContent: 'Keine Einzelheiten',
      changeAbout: 'Auf der Agenten-Seite ändern',
      relations: {
        similar_to: 'Ähnliche Erinnerungen',
        from_session: 'Aus demselben Gespräch',
        see_also: 'Verbundene Seiten',
        about_you: 'Über dich',
      } as Record<string, string>,
    },
  },
} as const;
