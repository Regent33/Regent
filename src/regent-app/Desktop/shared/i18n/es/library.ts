const num = (n: number) => n.toLocaleString('es');
const many = (n: number, one: string, more: string) => `${num(n)} ${n === 1 ? one : more}`;
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} bytes` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${many(pages, 'página', 'páginas')}, ${many(links, 'enlace', 'enlaces')}, de ${many(sources, 'fuente', 'fuentes')}`,
    empty: 'Tu Biblioteca está vacía',
    emptyHint: 'Añade un archivo o una página web. Regent escribe páginas enlazadas sobre ello y cita la fuente de cada línea.',
    error: 'No se pudo cargar la Biblioteca',
    canvasLabel: (pages: number) =>
      `Mapa de ${many(pages, 'página', 'páginas')}. Las flechas lo mueven, más y menos cambian el zoom, 0 lo muestra entero. Usa la búsqueda para abrir una página.`,
    search: { label: 'Buscar en la Biblioteca', none: 'Ninguna página coincide' },
    panel: { label: 'Detalles de la página', noLinks: 'Aún no está enlazada con otra página' },
  },
  openFolder: 'Abrir la carpeta',
  yours: 'Escrito por ti',
  add: {
    open: 'Añadir archivo o enlace',
    title: 'Añadir a la Biblioteca',
    label: 'Ruta de un archivo o dirección web',
    placeholder: 'Pega una ruta o dirección web',
    next: 'Continuar',
    choose: 'Elegir archivo…',
    fileTypes: 'Documentos',
    drop: 'O suelta un archivo en esta página.',
    dropping: 'Suéltalo para añadirlo a la Biblioteca',
    one: 'De uno en uno, por favor: suelta el siguiente cuando este haya entrado.',
    checking: (name: string) => `Leyendo ${name} en este equipo…`,
    price: (name: string, bytes: number) => `${name}, ${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} lee unos ${num(reads)} tokens y escribe hasta ${num(writes)}. Aún no se le ha enviado nada.`,
    yes: 'Añadir',
    cancel: 'Cancelar',
    adding: (name: string) => `Escribiendo páginas sobre ${name}. Puede tardar unos minutos.`,
    already: (name: string) => `${name} ya está en la Biblioteca.`,
    added: (name: string, pages: number) => `Añadido ${name}: ${many(pages, 'página', 'páginas')}.`,
  },
  check: {
    open: 'Revisar',
    title: 'Revisión de las páginas',
    checking: 'Repasando las páginas…',
    none: 'No hay enlaces rotos, fuentes perdidas ni páginas sueltas.',
    found: (n: number) => many(n, 'cosa que revisar', 'cosas que revisar'),
    deep: 'Buscar contradicciones',
    yes: 'Comparar páginas',
    comparing: 'Comparando las páginas. Puede tardar unos minutos. Quédate aquí para ver la respuesta.',
    noConflicts: 'El modelo no encontró contradicciones.',
  },
} as const;
