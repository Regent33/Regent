export const localModels = {
  title: 'Modelos locales',
  hint: 'Servidores que ejecutas en este PC. No hace falta clave: Regent habla con ellos directamente.',
  noKey: 'Sin clave',
  baseUrlLabel: 'URL base',
  save: 'Guardar',
  add: 'Añadir',
  added: 'Añadido',
  refresh: 'Comprobar',
  steps: [
    'Descarga Ollama y ábrelo. Es gratis.',
    'Elige un modelo en su ventana y escríbele una vez. Entonces se descarga solo.',
    'Vuelve aquí y pulsa «Comprobar», y luego «Añadir».',
  ],
  getOllama: 'Descargar Ollama',
  others: 'Otros servidores',
  badAddress: 'Esta dirección no es correcta. Tiene esta forma: http://localhost:11434',
  checking: 'Comprobando…',
  addOption: (label: string): string => `${label} · añadir`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} no está en marcha en ${url}. Inícialo con \`${start}\`.`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} está en marcha pero no muestra ningún modelo. Carga uno y vuelve a comprobar.`
      : `${name} está en marcha pero aún no tiene modelos. Consigue uno: \`${load}\`.`,
  models: (n: number): string => (n === 1 ? '1 modelo' : `${n} modelos`),
  keys: {
    looksLike: (shape: string): string => `Se parece a ${shape}`,
    getKey: 'Conseguir clave',
    noPrefix: 'Sin prefijo fijo',
    local: 'Solo si pusiste una clave en tu propio servidor. La mayoría no la necesita.',
    notes: {
      OLLAMA_API_KEY: 'Solo para el servicio en la nube de Ollama (ollama.com). Ollama local en este PC no necesita clave.',
      HIGGSFIELD_API_KEY: 'Dos partes con dos puntos en medio: el ID de la clave y luego el secreto que venía con ella.',
    } as Record<string, string>,
  },
} as const;
