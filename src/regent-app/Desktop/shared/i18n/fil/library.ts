const num = (n: number) => n.toLocaleString('fil');
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} byte` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${num(pages)} pahina, ${num(links)} link, mula sa ${num(sources)} pinagkunan`,
    empty: 'Walang laman ang Library mo',
    emptyHint: 'Magdagdag ng file o web page. Gagawa si Regent ng mga naka-link na pahina tungkol dito at babanggitin ang pinagkunan ng bawat linya.',
    error: 'Hindi ma-load ang Library',
    canvasLabel: (pages: number) =>
      `Mapa ng ${num(pages)} pahina. Arrow keys para igalaw, plus at minus para i-zoom, 0 para makita lahat. Gamitin ang paghahanap para magbukas ng pahina.`,
    search: { label: 'Hanapin sa Library', none: 'Walang pahinang tugma riyan' },
    panel: { label: 'Detalye ng pahina', noLinks: 'Wala pang ka-link na pahina' },
  },
  openFolder: 'Buksan ang folder',
  yours: 'Isinulat mo',
  add: {
    open: 'Magdagdag ng file o link',
    title: 'Idagdag sa Library',
    label: 'Path ng file, o web address',
    placeholder: 'Mag-paste ng path o web address',
    next: 'Magpatuloy',
    choose: 'Pumili ng file…',
    fileTypes: 'Mga dokumento',
    drop: 'O bitawan ang file sa page na ito.',
    dropping: 'Bitawan para idagdag sa Library',
    one: 'Isa-isa lang: bitawan ang susunod na file kapag tapos na ito.',
    checking: (name: string) => `Binabasa ang ${name} sa computer na ito…`,
    price: (name: string, bytes: number) => `${name}, ${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `Magbabasa ang ${model} ng mga ${num(reads)} token at magsusulat ng hanggang ${num(writes)}. Wala pang naipapadala rito.`,
    yes: 'Idagdag',
    cancel: 'Cancel',
    adding: (name: string) => `Gumagawa ng mga pahina tungkol sa ${name}. Puwedeng abutin ng ilang minuto.`,
    already: (name: string) => `Nasa Library na ang ${name}.`,
    added: (name: string, pages: number) => `Naidagdag ang ${name}: ${num(pages)} pahina.`,
  },
  check: {
    open: 'Suriin',
    title: 'Pagsusuri ng mga pahina',
    checking: 'Tinitingnan ang mga pahina…',
    none: 'Walang sirang link, nawawalang pinagkunan o pahinang walang ka-link.',
    found: (n: number) => `${num(n)} bagay na dapat tingnan`,
    deep: 'Hanapin ang magkasalungat',
    yes: 'Paghambingin',
    comparing: 'Pinaghahambing ang mga pahina. Puwedeng abutin ng ilang minuto. Manatili rito para makita ang sagot.',
    noConflicts: 'Walang nakitang magkasalungat ang model.',
  },
} as const;
