const ENDS: Record<string, string> = { stuck: 'bloquée',
  finished: 'terminée', failed: 'échouée', timed_out: 'trop longue', cancelled: 'arrêtée', interrupted: 'interrompue',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? state.replace('_', ' ');
const agents = (n: number): string => (n === 1 ? '1 agent' : `${n} agents`);

export const jobs = {
  jobs: {
    running: (n: number): string => (n === 1 ? '1 tâche en cours' : `${n} tâches en cours`),
    openChat: 'Ouvrir la discussion qui l’a lancée',
    working: 'Une tâche de fond travaille pour cette discussion',
    step: (n: number): string => (n === 1 ? '1 étape' : `${n} étapes`),
    starting: 'Démarrage',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))} s`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes} min`;
      return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
    },
    view: 'Voir le travail',
    cancel: 'Arrêter',
    cancelLabel: (label: string): string => `Arrêter la tâche : ${label}`,
    cancelling: 'Arrêt en cours…',
    pause: 'Pause',
    pauseLabel: (label: string): string => `Mettre la tâche en pause : ${label}`,
    resume: 'Reprendre',
    resumeLabel: (label: string): string => `Reprendre la tâche : ${label}`,
    pausing: 'Pause après cette étape',
    paused: 'En pause',
    tell: 'Lui dire',
    tellLabel: (label: string): string => `Dire quelque chose à la tâche : ${label}`,
    tellHint: 'Dites-lui quelque chose',
    send: 'Envoyer',
    told: 'Envoyé. Lu avant la prochaine étape.',
    tellFailed: 'Non envoyé. La tâche vient peut-être de se terminer.',
    cardLabel: (label: string): string => `Tâche de fond : ${label}`,
    workTitle: (label: string): string => `${label} · tâche de fond`,
    readOnly: 'Lecture seule. La tâche continue pendant que vous regardez.',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} remet en place les fichiers écrits avec ses outils de fichiers. Les changements faits dans le terminal ne sont pas encore suivis.`,
    close: 'Fermer',
    closeTitle: 'Fermer Regent ?',
    closeWarning: (n: number): string =>
      n === 1
        ? '1 tâche est en cours. Fermer Regent l’arrête (elle sera marquée interrompue).'
        : `${n} tâches sont en cours. Fermer Regent les arrête (elles seront marquées interrompues).`,
    keepOpen: 'Annuler',
    closeAnyway: 'Fermer',
    closeUnsaved: (files: string): string => `Pas encore enregistré, et perdu si vous fermez : ${files}.`,
    /** A job waits for a yes or an answer. */
    needsYou: 'Attend votre réponse',
    notifyTitle: (state: string): string => `Tâche de fond ${ended(state)}`,
    noWork: 'Aucune étape. La tâche n’a pas encore utilisé d’outil.',
    loadFailed: (message: string): string => `Impossible de charger ce que fait la tâche : ${message}`,
    agents,
    mapTitle: 'Carte des agents',
    mapOpen: (n: number): string => `Carte des agents : ${agents(n)} au travail pour cette discussion`,
    main: 'Cette discussion',
    mainWorking: 'Au travail',
    mainIdle: 'Vous attend',
    queued: 'En attente',
    stateWorking: 'Au travail',
    last: 'Dernière étape',
    openAgent: (label: string): string => `Ouvrir ${label}`,
    back: 'Retour',
    stopAgent: 'Arrêter l’agent',
  },
} as const;
