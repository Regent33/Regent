const ENDS: Record<string, string> = { stuck: 'atascada',
  finished: 'terminada', failed: 'fallida', timed_out: 'agotó el tiempo', cancelled: 'detenida', interrupted: 'interrumpida',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? state.replace('_', ' ');
const agents = (n: number): string => (n === 1 ? '1 agente' : `${n} agentes`);

export const jobs = {
  jobs: {
    running: (n: number): string => (n === 1 ? '1 tarea en curso' : `${n} tareas en curso`),
    openChat: 'Abrir el chat que la inició',
    working: 'Una tarea en segundo plano trabaja para este chat',
    step: (n: number): string => (n === 1 ? '1 paso' : `${n} pasos`),
    starting: 'Empezando',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))} s`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes} min`;
      return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
    },
    view: 'Ver trabajo',
    cancel: 'Detener',
    cancelLabel: (label: string): string => `Detener la tarea: ${label}`,
    cancelling: 'Deteniendo…',
    pause: 'Pausar',
    pauseLabel: (label: string): string => `Pausar la tarea: ${label}`,
    resume: 'Seguir',
    resumeLabel: (label: string): string => `Seguir con la tarea: ${label}`,
    pausing: 'Se pausa tras este paso',
    paused: 'En pausa',
    tell: 'Decirle',
    tellLabel: (label: string): string => `Decirle algo: ${label}`,
    tellHint: 'Dile algo',
    send: 'Enviar',
    told: 'Enviado. Lo lee antes del siguiente paso.',
    tellFailed: 'No se envió. Quizá la tarea acaba de terminar.',
    cardLabel: (label: string): string => `Tarea en segundo plano: ${label}`,
    workTitle: (label: string): string => `${label} · tarea en segundo plano`,
    readOnly: 'Solo lectura. La tarea sigue mientras miras.',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} restaura los archivos que escribió con sus herramientas de archivos. Los cambios hechos por la terminal aún no se registran.`,
    close: 'Cerrar',
    closeTitle: '¿Cerrar Regent?',
    closeWarning: (n: number): string =>
      n === 1
        ? 'Hay 1 tarea en curso. Al cerrar Regent se detiene (aparecerá como interrumpida).'
        : `Hay ${n} tareas en curso. Al cerrar Regent se detienen (aparecerán como interrumpidas).`,
    keepOpen: 'Cancelar',
    closeAnyway: 'Cerrar',
    closeUnsaved: (files: string): string => `Sin guardar, y se pierde al cerrar: ${files}.`,
    /** A job waits for a yes or an answer. */
    needsYou: 'Necesita tu respuesta',
    notifyTitle: (state: string): string => `Tarea en segundo plano: ${ended(state)}`,
    noWork: 'Aún no hay pasos. La tarea no ha usado ninguna herramienta.',
    loadFailed: (message: string): string => `No se pudo cargar lo que hace la tarea: ${message}`,
    agents,
    mapTitle: 'Mapa de agentes',
    mapOpen: (n: number): string => `Mapa de agentes: ${agents(n)} en este chat`,
    main: 'Este chat',
    mainWorking: 'Trabajando',
    mainIdle: 'Te espera',
    queued: 'En cola',
    stateWorking: 'Trabajando',
    last: 'Último paso',
    openAgent: (label: string): string => `Abrir ${label}`,
    back: 'Atrás',
    stopAgent: 'Detener agente',
  },
} as const;
