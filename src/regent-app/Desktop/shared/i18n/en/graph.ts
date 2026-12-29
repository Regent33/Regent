import { library } from './library';

const many = (n: number, one: string, more: string) => `${n.toLocaleString('en')} ${n === 1 ? one : more}`;

export const graph = {
  graph: {
    title: 'Knowledge graph',
    open: 'Open knowledge graph',
    close: 'Close the knowledge graph',
    views: { label: 'What to show', memory: 'Memories', timeline: 'Timeline', library: 'Library' },
    timeline: {
      label: 'What Regent learned, by day',
      count: (things: number) => `${many(things, 'thing', 'things')} learned`,
      today: 'Today',
      yesterday: 'Yesterday',
    },
    memory: {
      count: (memories: number, links: number, _sources: number) =>
        `${many(memories, 'memory', 'memories')}, ${many(links, 'link', 'links')}`,
      empty: 'No memories yet',
      emptyHint: 'Tell Regent something worth keeping. It shows up here, linked to what it goes with.',
      error: 'Could not load the knowledge graph',
      canvasLabel: (memories: number) =>
        `Map of ${many(memories, 'memory', 'memories')}. Arrow keys move it, plus and minus zoom, 0 shows all of it. Use the search to open a memory.`,
      search: { label: 'Search memories', none: 'No memory matches that' },
      panel: { label: 'Memory details', noLinks: 'Not linked to anything yet' },
    },
    library,
    emptyAction: 'Start a chat',
    retry: 'Try again',
    zoomIn: 'Zoom in',
    zoomOut: 'Zoom out',
    fit: 'Show everything',
    kindsLabel: 'Kinds of memory',
    you: 'You',
    onlyKind: (kind: string) => `Show only: ${kind}`,
    /** The kinds Regent writes today; any other shows its own name. */
    kinds: {
      memory: 'Memory',
      user: 'About you',
      episode: 'Conversation',
      entity: 'Person or thing',
      fact: 'Fact',
      goal: 'Goal',
      preference: 'Preference',
      habit: 'Habit',
      constraint: 'Constraint',
      page: 'Page',
      skill: 'Skill',
    } as Record<string, string>,
    search: {
      results: 'Search results',
      found: (n: number, shown: number) =>
        n > shown ? `First ${shown} of ${n.toLocaleString('en')} matches` : many(n, 'match', 'matches'),
    },
    panel: {
      close: 'Close',
      noContent: 'No details',
      changeAbout: 'Change it on the Agents page',
      /** How memories are linked; any other link shows its own name. */
      relations: {
        similar_to: 'Similar memories',
        from_session: 'From the same conversation',
        see_also: 'Linked pages',
        about_you: 'About you',
      } as Record<string, string>,
    },
  },
} as const;
