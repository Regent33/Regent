const chats = (n: number) => (n === 1 ? '1 chat' : `${n} chats`);

export const messaging = {
  messaging: {
    title: 'Mensajería',
    about: 'Habla con Regent desde las aplicaciones que ya usas.',
    state: (setUp: boolean, count: number) =>
      setUp ? `Configurada, ${count === 0 ? 'aún sin chats' : chats(count)}` : `${chats(count)}, configuración sin terminar`,
    open: 'Abrir',
    add: 'Añadir una app',
    setup: 'Configuración',
    fields:
      'Se guardan una sola vez, para todos tus perfiles. Reinicia la mensajería para aplicarlos y comprueba quién puede escribir a Regent antes de usarlo.',
    telegram: [
      'En Telegram, envía /newbot a BotFather. Te pide un nombre y te da un token.',
      'Pega ese token abajo y guárdalo.',
      'En la página Mensajería, activa «Responder en mis apps de mensajería». Si ya está activado, reinicia la mensajería.',
      'Escribe a tu nuevo bot. Te dirá tu número. Guárdalo abajo, en el segundo campo, y reinicia la mensajería.',
    ],
    openBot: 'Abrir BotFather',
    guide: 'Abrir la guía',
    check: 'Comprobar lo guardado',
    missing: (names: string) => `Falta: ${names}`,
    present: 'Todo lo necesario está guardado. Esto no prueba la conexión.',
    messages: (n: number) => (n === 1 ? '1 mensaje' : `${n} mensajes`),
    restart: 'Reiniciar la mensajería',
    gateway: {
      title: 'Responder en mis apps de mensajería',
      starting: 'Iniciando…',
      stopping: 'Deteniendo…',
      running: (apps: string) => `Activado. Regent responde en ${apps}, también con esta App cerrada.`,
      stopped: 'Desactivado. Nadie recibe allí respuesta de Regent.',
      failed: 'No está en marcha.',
      unknown: 'Mirando cómo está…',
      model: 'Modelo para estos chats',
      modelAbout: 'El cambio vale desde la próxima respuesta, sin reiniciar.',
      sameModel: 'El mismo que en la App',
      atLogin: 'Iniciar cuando entro en el equipo',
      atLoginAbout: 'Así funciona desde que inicias sesión en este ordenador.',
      address: (where: string) => `Las apps que envían a una dirección web, como Slack y WhatsApp, llegan a Regent en ${where}. Haz que tu túnel las lleve ahí.`,
      why: {
        nothingSetUp: 'Aún no hay ninguna app configurada. Añade una abajo y luego activa esto.',
        refused: (app: string) => `${app} rechazó la clave. Guarda una nueva abajo y luego activa esto.`,
        busy: (app: string) => `Otro programa usa el mismo bot de ${app}. Detén primero ese.`,
        offline: (app: string) => `Ahora no se puede llegar a ${app}. Regent sigue intentándolo.`,
        address: (where: string) => `Otro programa usa ${where}, adonde algunas apps envían sus mensajes. Cierra ese programa.`,
        config: 'Los ajustes no se pueden usar tal como están.',
        noProgram: 'Aquí falta una parte de Regent. Instálalo de nuevo.',
        ended: 'Se detuvo solo. Actívalo otra vez.',
      },
    },
  },
} as const;
