export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: 'Fait pour servir.',
    starters: [
      { label: 'Prévoir ma semaine', text: 'Prépare ma semaine à partir de mon agenda' },
      { label: 'Des notes au PDF', text: 'Fais de ces notes un PDF d’une page' },
      { label: 'Surveiller une page', text: 'Préviens-moi quand cette page web change : ' },
    ],
  },
  needsModel: {
    text: 'Regent a besoin d’un modèle pour vous répondre. Utilisez celui d’un fournisseur ou un modèle qui tourne sur cet ordinateur.',
    key: 'Ajouter une clé',
    local: 'Utiliser cet ordinateur',
    choose: 'Choisir un modèle',
  },
  ui: {
    loading: 'En cours',
    errorTitle: 'Un problème est survenu',
    stopped: 'Cette page s’est arrêtée',
    stoppedAbout: 'Le reste de Regent continue. La raison est dans le journal.',
    loadAgain: 'Recharger',
    comingSoon: 'Cette page est prévue, mais pas encore faite.',
  },
  pages: {
    skills: 'Compétences, outils et connecteurs',
    settings: 'Réglages',
  },
  splash: {
    connecting: 'Connexion',
  },
  media: {
    openSettings: 'Paramètres Windows',
    tryAgain: 'Réessayer',
    unnamed: {
      microphone: (n: number): string => `Micro ${n}`,
      camera: (n: number): string => `Caméra ${n}`,
    },
    microphone: {
      blocked:
        'Windows bloque le micro. Activez l’accès au microphone et « Autoriser les applications de bureau à accéder à votre microphone », puis réessayez.',
      missing: 'Aucun micro trouvé. Branchez-en un, ou choisissez-en un autre dans Réglages → Voix.',
      busy: 'Une autre application utilise le micro. Fermez-la et réessayez.',
      other: 'Le micro n’a pas démarré. Réessayez, ou choisissez-en un autre dans Réglages → Voix.',
      silent:
        '« {device} » n’envoie aucun son. Choisissez votre micro dans Réglages → Voix, ou faites-en le périphérique d’enregistrement par défaut de Windows.',
    },
    camera: {
      blocked:
        'Windows bloque la caméra. Activez l’accès à la caméra et « Autoriser les applications de bureau à accéder à votre caméra », puis réessayez.',
      missing: 'Aucune caméra trouvée. Branchez-en une, ou choisissez-en une autre dans Réglages → Voix.',
      busy: 'Une autre application utilise la caméra. Fermez-la et réessayez.',
      other: 'La caméra n’a pas démarré. Réessayez, ou choisissez-en une autre dans Réglages → Voix.',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: 'Choisir une heure',
    pickDay: 'Choisir un jour',
    hours: 'Heures',
    minutes: 'Minutes',
    hour: (h: string): string => `${h} heures`,
    minute: (m: number): string => `${m} minutes`,
    half: 'Moitié de la journée',
    earlier: 'Mois précédent',
    later: 'Mois suivant',
    today: 'Aujourd’hui',
  },
  contextMenu: {
    cut: 'Couper',
    copy: 'Copier',
    paste: 'Coller',
    selectAll: 'Tout choisir',
    failed: (action: string): string => `Échec de « ${action} ». Vérifiez la sélection ou utilisez le raccourci clavier.`,
  },
} as const;
