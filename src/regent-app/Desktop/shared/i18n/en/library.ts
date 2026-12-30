// The Library (second brain) on the graph page. `words` has the shape of the
// memories' own words in graph.ts, so the page reads either.
const many = (n: number, one: string, more: string) => `${n.toLocaleString('en')} ${n === 1 ? one : more}`;
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} bytes` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${many(pages, 'page', 'pages')}, ${many(links, 'link', 'links')}, from ${many(sources, 'source', 'sources')}`,
    empty: 'Your Library is empty',
    emptyHint: 'Add a file or a web page. Regent writes linked pages about it and names the source of every line.',
    error: 'Could not load the Library',
    canvasLabel: (pages: number) =>
      `Map of ${many(pages, 'page', 'pages')}. Arrow keys move it, plus and minus zoom, 0 shows all of it. Use the search to open a page.`,
    search: { label: 'Search the Library', none: 'No page matches that' },
    panel: { label: 'Page details', noLinks: 'Not linked to another page yet' },
  },
  openFolder: 'Open the folder',
  yours: 'Written by you',
  add: {
    open: 'Add a file or link',
    title: 'Add to the Library',
    label: 'Path of a file, or a web address',
    placeholder: 'Paste a path or web address',
    next: 'Continue',
    choose: 'Choose a file…',
    fileTypes: 'Documents',
    drop: 'Or drop a file on this page.',
    dropping: 'Drop it to add it to the Library',
    one: 'One at a time, please: drop the next file when this one is in.',
    checking: (name: string) => `Reading ${name} on this computer…`,
    price: (name: string, bytes: number) => `${name}, ${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} reads about ${reads.toLocaleString('en')} tokens and writes up to ${writes.toLocaleString('en')}. Nothing has been sent to it yet.`,
    yes: 'Add it',
    cancel: 'Cancel',
    adding: (name: string) => `Writing pages about ${name}. This can take a few minutes.`,
    already: (name: string) => `${name} is already in the Library.`,
    added: (name: string, pages: number) => `Added ${name}: ${many(pages, 'page', 'pages')}.`,
  },
  check: {
    open: 'Check',
    title: 'Check of the pages',
    checking: 'Looking through the pages…',
    none: 'No broken links, lost sources or pages nothing links to.',
    found: (n: number) => many(n, 'thing to look at', 'things to look at'),
    deep: 'Find contradictions',
    yes: 'Compare the pages',
    comparing: 'Comparing the pages. This can take a few minutes. Stay here to see the answer.',
    noConflicts: 'The model found no contradictions.',
  },
} as const;
