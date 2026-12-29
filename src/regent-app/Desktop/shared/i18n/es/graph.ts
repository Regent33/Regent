import { library } from './library';

const many = (n: number, one: string, more: string) => `${n.toLocaleString('es')} ${n === 1 ? one : more}`;

export const graph = {
  graph: {
    title: 'Mapa de saber',
    open: 'Abrir el mapa de saber',
    close: 'Cerrar el mapa de saber',
    views: { label: 'Qué mostrar', memory: 'Recuerdos', timeline: 'Cronología', library: 'Biblioteca' },
    timeline: {
      label: 'Lo que Regent aprendió, por días',
      count: (things: number) => many(things, 'cosa aprendida', 'cosas aprendidas'),
      today: 'Hoy',
      yesterday: 'Ayer',
    },
    memory: {
      count: (memories: number, links: number) =>
        `${many(memories, 'recuerdo', 'recuerdos')}, ${many(links, 'enlace', 'enlaces')}`,
      empty: 'Aún no hay recuerdos',
      emptyHint: 'Cuéntale a Regent algo que valga la pena guardar. Aparecerá aquí, unido a lo que le corresponde.',
      error: 'No se pudo cargar el mapa de saber',
      canvasLabel: (memories: number) =>
        `Mapa de ${many(memories, 'recuerdo', 'recuerdos')}. Las flechas lo mueven, más y menos cambian el zoom, 0 lo muestra entero. Usa la búsqueda para abrir un recuerdo.`,
      search: { label: 'Buscar recuerdos', none: 'Ningún recuerdo coincide' },
      panel: { label: 'Detalles del recuerdo', noLinks: 'Aún no está unido a nada' },
    },
    library,
    emptyAction: 'Iniciar un chat',
    retry: 'Reintentar',
    zoomIn: 'Ampliar',
    zoomOut: 'Reducir',
    fit: 'Mostrar todo',
    kindsLabel: 'Tipos de recuerdo',
    you: 'Tú',
    onlyKind: (kind: string) => `Mostrar solo: ${kind}`,
    kinds: {
      memory: 'Recuerdo',
      user: 'Sobre ti',
      episode: 'Conversación',
      entity: 'Persona o cosa',
      fact: 'Dato',
      goal: 'Meta',
      preference: 'Preferencia',
      habit: 'Costumbre',
      constraint: 'Límite',
      page: 'Página',
      skill: 'Habilidad',
    } as Record<string, string>,
    search: {
      results: 'Resultados',
      found: (n: number, shown: number) =>
        n > shown ? `Primeros ${shown} de ${n.toLocaleString('es')} resultados` : many(n, 'resultado', 'resultados'),
    },
    panel: {
      close: 'Cerrar',
      noContent: 'Sin detalles',
      changeAbout: 'Cambiarlo en la página de agentes',
      relations: {
        similar_to: 'Recuerdos parecidos',
        from_session: 'De la misma conversación',
        see_also: 'Páginas enlazadas',
        about_you: 'Sobre ti',
      } as Record<string, string>,
    },
  },
} as const;
