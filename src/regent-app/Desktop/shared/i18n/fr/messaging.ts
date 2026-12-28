const chats = (n: number) => (n === 1 ? '1 discussion' : `${n} discussions`);

export const messaging = {
  messaging: {
    title: 'Messageries',
    about: 'Parlez à Regent depuis les applications que vous utilisez déjà.',
    state: (setUp: boolean, count: number) =>
      setUp ? `Configurée, ${count === 0 ? 'aucune discussion' : chats(count)}` : `${chats(count)}, configuration incomplète`,
    open: 'Ouvrir',
    add: 'Ajouter une app',
    setup: 'Configurer',
    fields:
      'Ces données sont enregistrées une seule fois, pour tous vos profils. Redémarrez les messageries pour les appliquer, et vérifiez qui peut écrire à Regent avant de vous en servir.',
    telegram: [
      'Dans Telegram, envoyez /newbot à BotFather. Il demande un nom et vous donne un jeton.',
      'Collez ce jeton ci-dessous et enregistrez-le.',
      'Sur la page Messageries, activez « Répondre dans mes messageries ». Si c’est déjà activé, redémarrez les messageries.',
      'Écrivez à votre nouveau bot. Il vous donne votre numéro. Enregistrez-le ci-dessous, dans le deuxième champ, puis redémarrez les messageries.',
    ],
    openBot: 'Ouvrir BotFather',
    guide: 'Ouvrir le guide',
    check: 'Vérifier',
    missing: (names: string) => `Il manque : ${names}`,
    present: 'Tout le nécessaire est enregistré. Cela ne teste pas la connexion.',
    messages: (n: number) => (n === 1 ? '1 message' : `${n} messages`),
    restart: 'Redémarrer les messageries',
    gateway: {
      title: 'Répondre dans mes messageries',
      starting: 'Démarrage…',
      stopping: 'Arrêt…',
      running: (apps: string) => `Activé. Regent répond dans ${apps}, même quand cette App est fermée.`,
      stopped: 'Désactivé. Personne n’y reçoit de réponse de Regent.',
      failed: 'Ne tourne pas.',
      unknown: 'Vérification de son état…',
      model: 'Modèle pour ces discussions',
      modelAbout: 'Un changement vaut dès la prochaine réponse, sans redémarrage.',
      sameModel: 'Le même que dans l’App',
      atLogin: 'Démarrer à l’ouverture de session',
      atLoginAbout: 'Les messageries fonctionnent alors dès que vous ouvrez votre session.',
      address: (where: string) => `Les apps qui envoient à une adresse web, comme Slack et WhatsApp, joignent Regent à ${where}. Dirigez votre tunnel vers elle.`,
      why: {
        nothingSetUp: 'Aucune app n’est encore configurée. Ajoutez-en une ci-dessous, puis activez.',
        refused: (app: string) => `${app} a refusé la clé. Enregistrez-en une nouvelle ci-dessous, puis activez.`,
        busy: (app: string) => `Un autre programme utilise le même bot ${app}. Arrêtez d’abord celui-là.`,
        offline: (app: string) => `${app} est injoignable pour l’instant. Regent continue d’essayer.`,
        address: (where: string) => `Un autre programme occupe ${where}, où certaines apps envoient leurs messages. Fermez ce programme.`,
        config: 'Les réglages ne sont pas utilisables en l’état.',
        noProgram: 'Il manque ici une partie de Regent. Réinstallez-le.',
        ended: 'Elle s’est arrêtée toute seule. Activez-la de nouveau.',
      },
    },
  },
} as const;
