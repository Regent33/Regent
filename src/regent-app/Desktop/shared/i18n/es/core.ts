export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: 'Hecho para servir.',
    starters: [
      { label: 'Planifica mi semana', text: 'Planifica mi semana con mi calendario' },
      { label: 'Notas a PDF', text: 'Convierte estas notas en un PDF de una página' },
      { label: 'Vigila una web', text: 'Avísame cuando cambie esta página web: ' },
    ],
  },
  needsModel: {
    text: 'Regent necesita un modelo para responderte. Usa uno de un proveedor o uno que funcione en este ordenador.',
    key: 'Añadir una clave',
    local: 'Usar este ordenador',
    choose: 'Elegir un modelo',
  },
  ui: {
    loading: 'Trabajando',
    errorTitle: 'Algo salió mal',
    stopped: 'Esta página dejó de funcionar',
    stoppedAbout: 'El resto de Regent sigue. El motivo está en el registro.',
    loadAgain: 'Cargar de nuevo',
    comingSoon: 'Esta página está prevista, pero aún no está hecha.',
  },
  pages: {
    skills: 'Habilidades, herramientas y conectores',
    settings: 'Ajustes',
  },
  splash: {
    connecting: 'Conectando',
  },
  media: {
    openSettings: 'Abrir ajustes de Windows',
    tryAgain: 'Reintentar',
    unnamed: {
      microphone: (n: number): string => `Micrófono ${n}`,
      camera: (n: number): string => `Cámara ${n}`,
    },
    microphone: {
      blocked:
        'Windows está bloqueando el micrófono. Activa el acceso al micrófono y “Permitir que las aplicaciones de escritorio accedan al micrófono”, y vuelve a intentarlo.',
      missing: 'No se encontró ningún micrófono. Conecta uno o elige otro en Ajustes → Voz.',
      busy: 'Otra aplicación está usando el micrófono. Ciérrala y vuelve a intentarlo.',
      other: 'No se pudo iniciar el micrófono. Vuelve a intentarlo o elige otro en Ajustes → Voz.',
      silent:
        '“{device}” no envía ningún sonido. Elige tu micrófono en Ajustes → Voz o ponlo como dispositivo de grabación predeterminado de Windows.',
    },
    camera: {
      blocked:
        'Windows está bloqueando la cámara. Activa el acceso a la cámara y “Permitir que las aplicaciones de escritorio accedan a la cámara”, y vuelve a intentarlo.',
      missing: 'No se encontró ninguna cámara. Conecta una o elige otra en Ajustes → Voz.',
      busy: 'Otra aplicación está usando la cámara. Ciérrala y vuelve a intentarlo.',
      other: 'No se pudo iniciar la cámara. Vuelve a intentarlo o elige otra en Ajustes → Voz.',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: 'Elige una hora',
    pickDay: 'Elige un día',
    hours: 'Horas',
    minutes: 'Minutos',
    hour: (h: string): string => `${h} en punto`,
    minute: (m: number): string => `${m} minutos`,
    half: 'Mitad del día',
    earlier: 'Mes anterior',
    later: 'Mes siguiente',
    today: 'Hoy',
  },
  contextMenu: {
    cut: 'Cortar',
    copy: 'Copiar',
    paste: 'Pegar',
    selectAll: 'Seleccionar todo',
    failed: (action: string): string => `No se pudo usar «${action}». Revisa la selección o usa el atajo de teclado.`,
  },
} as const;
