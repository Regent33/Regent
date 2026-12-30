const ENDS: Record<string, string> = { stuck: 'naipit',
  finished: 'tapos na', failed: 'pumalya', timed_out: 'naubusan ng oras', cancelled: 'itinigil', interrupted: 'naputol',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? state.replace('_', ' ');

export const jobs = {
  jobs: {
    running: (n: number): string => `${n} job ang tumatakbo`,
    openChat: 'Buksan ang chat na nagsimula nito',
    working: 'May background job na nagtatrabaho para sa chat na ito',
    step: (n: number): string => `${n} hakbang`,
    starting: 'Nagsisimula',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))}s`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes}m`;
      return `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
    },
    view: 'Tingnan',
    cancel: 'Itigil',
    cancelLabel: (label: string): string => `Itigil ang job: ${label}`,
    cancelling: 'Itinitigil…',
    pause: 'I-pause',
    pauseLabel: (label: string): string => `I-pause ang job: ${label}`,
    resume: 'Ituloy',
    resumeLabel: (label: string): string => `Ituloy ang job: ${label}`,
    pausing: 'Hihinto pagkatapos ng hakbang na ito',
    paused: 'Naka-pause',
    tell: 'Sabihan',
    tellLabel: (label: string): string => `Sabihan ang job: ${label}`,
    tellHint: 'May sabihin sa job',
    send: 'Ipadala',
    told: 'Naipadala. Babasahin nito bago ang susunod na hakbang.',
    tellFailed: 'Hindi naipadala. Baka katatapos lang ng job.',
    cardLabel: (label: string): string => `Background job: ${label}`,
    workTitle: (label: string): string => `${label} · background job`,
    readOnly: 'Pang-basa lang. Tuloy ang job habang nanonood ka.',
    undoNote: (id: string): string =>
      `Ibinabalik ng regent jobs undo ${id} ang mga file na isinulat nito gamit ang mga file tool. Hindi pa naitatala ang mga pagbabagong ginawa sa terminal.`,
    close: 'Isara',
    closeTitle: 'Isara ang Regent?',
    closeWarning: (n: number): string =>
      `${n} job ang tumatakbo. Titigil ${n === 1 ? 'ito' : 'ang mga ito'} kapag isinara ang Regent (lalabas na naputol).`,
    keepOpen: 'Cancel',
    closeAnyway: 'Isara',
    closeUnsaved: (files: string): string => `Hindi pa nase-save, at mawawala kapag isinara: ${files}.`,
    /** A job waits for a yes or an answer. */
    needsYou: 'Kailangan ang sagot mo',
    notifyTitle: (state: string): string => `Background job: ${ended(state)}`,
    noWork: 'Wala pang hakbang. Hindi pa gumagamit ng tool ang job.',
    loadFailed: (message: string): string => `Hindi ma-load ang ginagawa ng job: ${message}`,
    agents: (n: number): string => `${n} agent`,
    mapTitle: 'Mapa ng mga agent',
    mapOpen: (n: number): string => `Mapa ng mga agent: ${n} agent ang nagtatrabaho para sa chat na ito`,
    main: 'Ang chat na ito',
    mainWorking: 'Nagtatrabaho',
    mainIdle: 'Hinihintay ka',
    queued: 'Nakapila',
    stateWorking: 'Nagtatrabaho',
    last: 'Huling hakbang',
    openAgent: (label: string): string => `Buksan ang ${label}`,
    back: 'Bumalik',
    stopAgent: 'Itigil',
  },
} as const;
