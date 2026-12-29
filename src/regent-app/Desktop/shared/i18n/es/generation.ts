export const generation = {
  title: 'Imagen, vídeo, sonido',
  description:
    'Quién hace las imágenes, los clips de vídeo con IA, la música y los sonidos. Los que están en tu propio equipo son gratis y funcionan sin conexión. Los que están en línea cuestan dinero, así que Regent muestra el precio y pregunta antes, incluso en modo Auto. Los vídeos hechos con Regent Create no cuestan nada y no necesitan nada de esto.',
  image: 'Imágenes',
  video: 'Clips de vídeo con IA',
  audio: 'Música y sonidos',
  provider: 'Proveedor',
  providers: {
    '': 'Preguntar siempre',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'Plan de ChatGPT (con Codex)',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI (gratis, en tu equipo)',
    webui: 'Stable Diffusion WebUI (gratis, en tu equipo)',
    localai: 'LocalAI (gratis, en tu equipo)',
    custom: 'Mi propia dirección',
  },
  planHint:
    'Las hace el propio programa Codex de OpenAI en este ordenador, con tu cuenta de ChatGPT. Las imágenes gastan parte del límite de Codex de tu plan y no cuestan nada más. Ningún plan de ChatGPT hace vídeo.',
  model: 'Modelo',
  modelHint: 'Su nombre exacto en la lista de modelos del proveedor.',
  modelPlaceholder: 'creador/modelo',
  running: 'Funcionando en {address}.',
  notRunning: 'No está en marcha.',
  example: 'p. ej. {name}',
  checkAgain: 'Comprobar',
  own: {
    comfyui: {
      model: 'Flujo',
      modelHint:
        'En ComfyUI elige Export (API), escribe {{prompt}} donde va el texto ({{lyrics}} para la letra de una canción) y guárdalo como archivo .json en la carpeta workflows dentro de la carpeta de Regent (.regent). Escribe aquí el nombre del archivo, sin .json.',
      addressHint: 'Déjalo vacío si ComfyUI está en este equipo con su dirección habitual.',
    },
    webui: {
      model: 'Checkpoint',
      modelHint: 'Su nombre tal como lo muestra la ventana de WebUI. Forge y SD.Next también sirven.',
      addressHint:
        'Inicia WebUI con --api. Déjalo vacío si está en este equipo con su dirección habitual.',
    },
    localai: {
      model: 'Modelo',
      modelHint: 'El nombre de un modelo que instalaste en LocalAI para esto.',
      addressHint: 'Déjalo vacío si LocalAI está en este equipo con su dirección habitual.',
    },
  },
  address: 'Dirección',
  addressHint:
    'Un servidor que acepta las peticiones de imagen de OpenAI. Si necesita una clave, guárdala en Claves API, en Proveedores de imágenes.',
  keysTitle: 'Claves',
  apply: 'Aplicar',
} as const;
