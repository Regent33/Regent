export const gatekeeperKeys = {
  note: 'Jev responde preguntas rápidas de sí o no y de elegir una, para que Regent actúe antes. La clave de OpenRouter es opcional: sin ella se usa la que tienes en Proveedores de LLM. Está apagado hasta que lo actives en Ajustes → Herramientas más rápidas (Jev).',
  local: 'Este equipo',
  localAbout:
    'Un modelo que ejecutas tú, por ejemplo con Ollama o LM Studio. Nada sale de este equipo y no cuesta nada. Basta con un modelo pequeño.',
  localModel: 'Modelo en este ordenador',
  localPick: 'Elige un modelo. En la lista están los instalados aquí.',
  localStopped:
    'Ningún servidor de modelos responde en {url}. Inicia Ollama o LM Studio y vuelve a abrir esta página.',
  localNone:
    'El servidor de modelos funciona, pero aún no tiene modelos. Consigue uno primero, por ejemplo con “ollama pull qwen3:1.7b”.',
  localHostHint:
    'Vacío usa {default}. Solo direcciones de este equipo. LM Studio: http://localhost:1234/v1',
  primary: 'Proveedor',
  standby: 'Proveedor de reserva',
  none: 'Ninguno',
  model: 'Modelo de {route}',
  noKey: 'Aún no hay clave para este proveedor.',
  invalid:
    'Los ajustes de Jev en config.yaml no son válidos ({why}), así que está apagado. Corrígelos o ejecuta “regent config unset gatekeeper” en una terminal.',
  apply: 'Aplicar',
  advanced: '{route}: servidor propio (avanzado)',
  baseUrl: 'URL base',
  baseUrlHint: 'Vacío usa {default}. Solo HTTPS (o http a este equipo). Escribe “default” para restablecer.',
  test: 'Probar conexión',
  testHint: 'Envía una frase inventada, nada de tus datos, y dice quién respondió.',
  testButton: 'Probar',
  testing: 'Probando…',
  testOk: '{route} respondió como {model} en {ms} ms',
  testFailed: 'La prueba falló: {why}',
  reasons: {
    no_key: 'No hay clave para Jev. Añade arriba la clave de TypeSafe o una de OpenRouter.',
    breaker: 'Todas las rutas están en pausa tras fallos recientes. Inténtalo dentro de un minuto.',
    busy: 'Jev pidió a Regent que vaya más despacio. Inténtalo en un momento.',
    timeout: 'No respondió a tiempo.',
    budget: 'El presupuesto de hoy para Jev está gastado.',
    rate_limit: 'Se alcanzó el límite por minuto del propio Regent.',
    off: 'REGENT_GATEKEEPER=off está puesto en este equipo.',
  },
} as const;

export const gatekeeperPanel = {
  title: 'Herramientas más rápidas (Jev)',
  description:
    'Jev, un modelo de decisión rápido, dice qué herramientas necesita una pregunta mientras Regent ya trabaja en ella. También puedes ajustarlo con “regent gatekeeper” en una terminal.',
  modeLabel: 'Usar Jev',
  voiceAbout:
    'Puede cargar antes las herramientas que necesita una pregunta, en Butler y Regent en todas partes. Apagado hasta que lo actives. No se usa con los modelos de IA en vivo.',
  voiceOpen: 'Configurar Jev',
  modes: {
    off: { name: 'Apagado', about: 'No se envía nada a Jev.' },
    shadow: {
      name: 'Observar',
      about: 'Se consulta a Jev en cada pregunta y se registran sus respuestas. Regent trabaja igual que antes.',
    },
    on: {
      name: 'Activo',
      about: 'Cuando Jev dice que una pregunta necesita una herramienta sin cargar, Regent la carga al momento.',
    },
  },
  callsLabel: 'Usarlo en llamadas',
  callsAbout: 'Butler y Regent en todas partes. El principio de cada pregunta que haces ahí también va a Jev.',
  callsNeedMode: 'Butler y Regent en todas partes. Elige primero Observar o Activo.',
  consentTitle: 'Antes de activarlo',
  agree: 'Aceptar y activar',
  cancel: 'Ahora no',
  whereTitle: 'Dónde funciona Jev',
  healthTitle: 'Estado',
  route: 'Ruta',
  noKey: 'Aún sin clave, añade una en Claves API',
  here: 'Funciona en este equipo, así que nada sale de él.',
  noModel: 'Aún no hay modelo, elige uno arriba',
  paused: 'En pausa tras fallos',
  today: 'Hoy',
  todayLine: '{decisions} decisiones, {fallbacks} sin usar.{speed} {spend} gastados.',
  typically: ' Normalmente {ms} ms.',
  spent: '{spent} de {budget}',
  recentTitle: 'Decisiones recientes',
  recentNone: 'Aún no hay. Elige Observar o Activo y pregunta algo a Regent.',
  refresh: 'Actualizar',
  fellBack: 'sin usar ({why})',
  late: 'respondió, pero demasiado tarde',
  answered: 'respondió',
  killSwitch: 'REGENT_GATEKEEPER=off está puesto en este equipo, así que sigue apagado.',
  drift: 'Jev respondió como {model}, no como la versión fijada.',
  speed:
    'Regent nunca espera a Jev. Una pregunta que necesita otra herramienta (tiempo, recordatorios, documentos) se ahorra un paso; las demás tardan lo mismo que antes.',
} as const;
