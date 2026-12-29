import { library } from './library';

const many = (n: number, one: string, more: string) => `${n.toLocaleString('fr')} ${n < 2 ? one : more}`;

export const graph = {
  graph: {
    title: 'Graphe de savoir',
    open: 'Ouvrir le graphe de savoir',
    close: 'Fermer le graphe de savoir',
    views: { label: 'Quoi afficher', memory: 'Souvenirs', timeline: 'Chronologie', library: 'Bibliothèque' },
    timeline: {
      label: 'Ce que Regent a appris, jour par jour',
      count: (things: number) => many(things, 'chose apprise', 'choses apprises'),
      today: 'Aujourd’hui',
      yesterday: 'Hier',
    },
    memory: {
      count: (memories: number, links: number) =>
        `${many(memories, 'souvenir', 'souvenirs')}, ${many(links, 'lien', 'liens')}`,
      empty: 'Aucun souvenir',
      emptyHint: 'Dites à Regent quelque chose qui mérite d’être gardé. Cela apparaît ici, relié à ce qui va avec.',
      error: 'Impossible de charger le graphe de savoir',
      canvasLabel: (memories: number) =>
        `Carte de ${many(memories, 'souvenir', 'souvenirs')}. Les flèches la déplacent, plus et moins zooment, 0 montre tout. Utilisez la recherche pour ouvrir un souvenir.`,
      search: { label: 'Chercher un souvenir', none: 'Aucun souvenir trouvé' },
      panel: { label: 'Détails du souvenir', noLinks: 'Pas encore relié' },
    },
    library,
    emptyAction: 'Commencer',
    retry: 'Réessayer',
    zoomIn: 'Agrandir',
    zoomOut: 'Réduire',
    fit: 'Tout afficher',
    kindsLabel: 'Types de souvenir',
    you: 'Vous',
    onlyKind: (kind: string) => `Afficher seulement : ${kind}`,
    kinds: {
      memory: 'Souvenir',
      user: 'À propos de vous',
      episode: 'Conversation',
      entity: 'Personne ou chose',
      fact: 'Fait',
      goal: 'Objectif',
      preference: 'Préférence',
      habit: 'Habitude',
      constraint: 'Contrainte',
      page: 'Page',
      skill: 'Compétence',
    } as Record<string, string>,
    search: {
      results: 'Résultats',
      found: (n: number, shown: number) =>
        n > shown ? `Les ${shown} premiers sur ${n.toLocaleString('fr')} résultats` : many(n, 'résultat', 'résultats'),
    },
    panel: {
      close: 'Fermer',
      noContent: 'Aucun détail',
      changeAbout: 'Modifier sur la page des agents',
      relations: {
        similar_to: 'Souvenirs proches',
        from_session: 'De la même conversation',
        see_also: 'Pages liées',
        about_you: 'À propos de vous',
      } as Record<string, string>,
    },
  },
} as const;
