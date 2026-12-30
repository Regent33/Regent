const ENDS: Record<string, string> = { stuck: 'hängt fest',
  finished: 'fertig', failed: 'fehlgeschlagen', timed_out: 'abgelaufen', cancelled: 'gestoppt', interrupted: 'unterbrochen',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? state.replace('_', ' ');
const agents = (n: number): string => (n === 1 ? '1 Agent' : `${n} Agenten`);

export const jobs = {
  jobs: {
    running: (n: number): string => (n === 1 ? '1 Job läuft' : `${n} Jobs laufen`),
    openChat: 'Den Chat öffnen, der ihn gestartet hat',
    working: 'Ein Hintergrundjob arbeitet für diesen Chat',
    step: (n: number): string => (n === 1 ? '1 Schritt' : `${n} Schritte`),
    starting: 'Startet',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))} s`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes} min`;
      return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
    },
    view: 'Ansehen',
    cancel: 'Stopp',
    cancelLabel: (label: string): string => `Job stoppen: ${label}`,
    cancelling: 'Stoppt…',
    pause: 'Pause',
    pauseLabel: (label: string): string => `Job pausieren: ${label}`,
    resume: 'Weiter',
    resumeLabel: (label: string): string => `Job fortsetzen: ${label}`,
    pausing: 'Pausiert nach diesem Schritt',
    paused: 'Pausiert',
    tell: 'Sagen',
    tellLabel: (label: string): string => `Dem Job etwas sagen: ${label}`,
    tellHint: 'Sag ihm etwas',
    send: 'Senden',
    told: 'Gesendet. Er liest es vor dem nächsten Schritt.',
    tellFailed: 'Nicht gesendet. Vielleicht ist der Job gerade fertig geworden.',
    cardLabel: (label: string): string => `Hintergrundjob: ${label}`,
    workTitle: (label: string): string => `${label} · Hintergrundjob`,
    readOnly: 'Nur lesen. Der Job arbeitet weiter, während du zusiehst.',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} stellt die Dateien wieder her, die er mit seinen Datei-Tools geschrieben hat. Änderungen über das Terminal werden noch nicht erfasst.`,
    close: 'Schließen',
    closeTitle: 'Regent schließen?',
    closeWarning: (n: number): string =>
      n === 1
        ? '1 Job läuft. Schließt du Regent, stoppt er (und gilt als unterbrochen).'
        : `${n} Jobs laufen. Schließt du Regent, stoppen sie (und gelten als unterbrochen).`,
    keepOpen: 'Abbrechen',
    closeAnyway: 'Schließen',
    closeUnsaved: (files: string): string => `Noch nicht gespeichert und beim Schließen weg: ${files}.`,
    /** A job waits for a yes or an answer. */
    needsYou: 'Braucht deine Antwort',
    notifyTitle: (state: string): string => `Hintergrundjob ${ended(state)}`,
    noWork: 'Noch keine Schritte. Der Job hat noch kein Tool benutzt.',
    loadFailed: (message: string): string => `Was der Job tut, ließ sich nicht laden: ${message}`,
    agents,
    mapTitle: 'Agentenkarte',
    mapOpen: (n: number): string => `Agentenkarte: ${agents(n)} für diesen Chat im Einsatz`,
    main: 'Dieser Chat',
    mainWorking: 'Arbeitet',
    mainIdle: 'Wartet auf dich',
    queued: 'Wartet',
    stateWorking: 'Arbeitet',
    last: 'Letzter Schritt',
    openAgent: (label: string): string => `${label} öffnen`,
    back: 'Zurück',
    stopAgent: 'Stoppen',
  },
} as const;
