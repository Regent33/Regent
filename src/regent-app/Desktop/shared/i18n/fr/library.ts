const num = (n: number) => n.toLocaleString('fr');
const many = (n: number, one: string, more: string) => `${num(n)} ${n < 2 ? one : more}`;
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} octets` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} Ko` : `${(bytes / 1024 / 1024).toFixed(1).replace('.', ',')} Mo`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${many(pages, 'page', 'pages')}, ${many(links, 'lien', 'liens')}, de ${many(sources, 'source', 'sources')}`,
    empty: 'Votre Bibliothèque est vide',
    emptyHint: 'Ajoutez un fichier ou une page web. Regent écrit des pages liées à son sujet et cite la source de chaque ligne.',
    error: 'Impossible de charger la Bibliothèque',
    canvasLabel: (pages: number) =>
      `Carte de ${many(pages, 'page', 'pages')}. Les flèches la déplacent, plus et moins zooment, 0 montre tout. Utilisez la recherche pour ouvrir une page.`,
    search: { label: 'Chercher dans la Bibliothèque', none: 'Aucune page trouvée' },
    panel: { label: 'Détails de la page', noLinks: 'Pas encore liée à une autre page' },
  },
  openFolder: 'Ouvrir le dossier',
  yours: 'Écrit par vous',
  add: {
    open: 'Ajouter fichier ou lien',
    title: 'Ajouter à la Bibliothèque',
    label: 'Chemin d’un fichier, ou adresse web',
    placeholder: 'Collez un chemin ou une adresse',
    next: 'Continuer',
    choose: 'Choisir un fichier…',
    fileTypes: 'Documents',
    drop: 'Ou déposez un fichier sur cette page.',
    dropping: 'Déposez-le pour l’ajouter à la Bibliothèque',
    one: 'Un à la fois, s’il vous plaît : déposez le suivant quand celui-ci est ajouté.',
    checking: (name: string) => `Lecture de ${name} sur cet ordinateur…`,
    price: (name: string, bytes: number) => `${name}, ${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} lit environ ${num(reads)} tokens et en écrit jusqu’à ${num(writes)}. Rien ne lui a encore été envoyé.`,
    yes: 'Ajouter',
    cancel: 'Annuler',
    adding: (name: string) => `Écriture de pages sur ${name}. Cela peut prendre quelques minutes.`,
    already: (name: string) => `${name} est déjà dans la Bibliothèque.`,
    added: (name: string, pages: number) => `${name} ajouté : ${many(pages, 'page', 'pages')}.`,
  },
  check: {
    open: 'Vérifier',
    title: 'Vérification des pages',
    checking: 'Examen des pages…',
    none: 'Aucun lien cassé, aucune source perdue, aucune page isolée.',
    found: (n: number) => many(n, 'point à voir', 'points à voir'),
    deep: 'Chercher les contradictions',
    yes: 'Comparer les pages',
    comparing: 'Comparaison des pages. Cela peut prendre quelques minutes. Restez ici pour voir la réponse.',
    noConflicts: 'Le modèle n’a trouvé aucune contradiction.',
  },
} as const;
