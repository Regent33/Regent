import { library } from './library';

const num = (n: number) => n.toLocaleString('fil');

export const graph = {
  graph: {
    title: 'Knowledge graph',
    open: 'Buksan ang knowledge graph',
    close: 'Isara ang knowledge graph',
    views: { label: 'Ano ang ipapakita', memory: 'Mga alaala', timeline: 'Timeline', library: 'Library' },
    timeline: {
      label: 'Mga natutunan ni Regent, ayon sa araw',
      count: (things: number) => `${num(things)} bagay ang natutunan`,
      today: 'Ngayon',
      yesterday: 'Kahapon',
    },
    memory: {
      count: (memories: number, links: number) => `${num(memories)} alaala, ${num(links)} link`,
      empty: 'Wala pang alaala',
      emptyHint: 'Sabihin kay Regent ang isang bagay na dapat tandaan. Lalabas ito rito, naka-link sa mga kaugnay nito.',
      error: 'Hindi ma-load ang knowledge graph',
      canvasLabel: (memories: number) =>
        `Mapa ng ${num(memories)} alaala. Arrow keys para igalaw, plus at minus para i-zoom, 0 para makita lahat. Gamitin ang paghahanap para magbukas ng alaala.`,
      search: { label: 'Hanapin sa mga alaala', none: 'Walang alaalang tugma riyan' },
      panel: { label: 'Detalye ng alaala', noLinks: 'Wala pang ka-link' },
    },
    library,
    emptyAction: 'Magsimula ng chat',
    retry: 'Subukan ulit',
    zoomIn: 'Lakihan',
    zoomOut: 'Liitan',
    fit: 'Ipakita lahat',
    kindsLabel: 'Mga uri ng alaala',
    you: 'Ikaw',
    onlyKind: (kind: string) => `Ipakita lang: ${kind}`,
    kinds: {
      memory: 'Alaala',
      user: 'Tungkol sa iyo',
      episode: 'Usapan',
      entity: 'Tao o bagay',
      fact: 'Katotohanan',
      goal: 'Layunin',
      preference: 'Kagustuhan',
      habit: 'Gawi',
      constraint: 'Limitasyon',
      page: 'Pahina',
      skill: 'Skill',
    } as Record<string, string>,
    search: {
      results: 'Mga nahanap',
      found: (n: number, shown: number) =>
        n > shown ? `Unang ${shown} sa ${num(n)} tugma` : `${num(n)} tugma`,
    },
    panel: {
      close: 'Isara',
      noContent: 'Walang detalye',
      changeAbout: 'Baguhin sa pahina ng Mga agent',
      relations: {
        similar_to: 'Mga kahawig na alaala',
        from_session: 'Mula sa parehong usapan',
        see_also: 'Mga naka-link na pahina',
        about_you: 'Tungkol sa iyo',
      } as Record<string, string>,
    },
  },
} as const;
