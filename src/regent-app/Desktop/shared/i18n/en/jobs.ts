// Background jobs: the card in the chat that started one, the sidebar
// spinner and the header chip (features/jobs).
export const jobs = {
  jobs: {
    running: (n: number): string => (n === 1 ? '1 job running' : `${n} jobs running`),
    openChat: 'Open the chat that started it',
    /** Sidebar row: this chat has a job working for it. */
    working: 'A background job is working for this chat',
    step: (n: number): string => (n === 1 ? '1 step' : `${n} steps`),
    starting: 'Starting',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))}s`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes}m`;
      return `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
    },
    view: 'View work',
    /** "Stop", not "Cancel": the card's button stops the job, and keeps its
     * name while it happens ("Stopping…"). */
    cancel: 'Stop',
    cancelLabel: (label: string): string => `Stop the job: ${label}`,
    cancelling: 'Stopping…',
    pause: 'Pause',
    pauseLabel: (label: string): string => `Pause the job: ${label}`,
    resume: 'Resume',
    resumeLabel: (label: string): string => `Resume the job: ${label}`,
    /** It ends the step it is on first, so the card says so. */
    pausing: 'Pausing after this step',
    paused: 'Paused',
    tell: 'Tell it',
    tellLabel: (label: string): string => `Tell it something: ${label}`,
    tellHint: 'Tell it something',
    send: 'Send',
    told: 'Sent. It reads this before its next step.',
    tellFailed: "Not sent. The job may have just ended.",
    cardLabel: (label: string): string => `Background job: ${label}`,
    workTitle: (label: string): string => `${label} · background job`,
    readOnly: 'Read-only. The job keeps working while you watch.',
    /** The known ceiling of undo, said where the job is shown (T5.2). */
    undoNote: (id: string): string =>
      `regent jobs undo ${id} puts back the files it wrote with its file tools. Changes made through the terminal aren't captured yet.`,
    close: 'Close',
    closeTitle: 'Close Regent?',
    closeWarning: (n: number): string =>
      `${n === 1 ? '1 job is' : `${n} jobs are`} running. Closing Regent stops ${n === 1 ? 'it' : 'them'} (${n === 1 ? 'it' : 'they'}'ll show as interrupted).`,
    keepOpen: 'Cancel',
    closeAnyway: 'Close',
    closeUnsaved: (files: string): string => `Not saved yet, and gone when you close: ${files}.`,
    /** A job waits for a yes or an answer. */
    needsYou: 'Needs your answer',
    notifyTitle: (state: string): string =>
      `Background job ${state === 'finished' ? 'finished' : state.replace('_', ' ')}`,
    noWork: 'No steps yet. The job has not used a tool.',
    loadFailed: (message: string): string => `Couldn't load what the job is doing: ${message}`,
    // The agent map in the chat box (features/jobs/presentation/AgentMap).
    agents: (n: number): string => (n === 1 ? '1 agent' : `${n} agents`),
    mapTitle: 'Agent map',
    mapOpen: (n: number): string => `Agent map: ${n === 1 ? '1 agent' : `${n} agents`} working for this chat`,
    main: 'This chat',
    mainWorking: 'Working',
    mainIdle: 'Waiting for you',
    queued: 'Queued',
    stateWorking: 'Working',
    last: 'Last step',
    openAgent: (label: string): string => `Open ${label}`,
    back: 'Back',
    stopAgent: 'Stop agent',
  },
} as const;
