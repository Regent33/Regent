export const gatekeeperKeys = {
  note: 'Jev répond aux questions rapides, oui ou non ou un choix parmi plusieurs, pour que Regent agisse plus vite. La clé OpenRouter est facultative : sans elle, celle de Fournisseurs LLM est utilisée. Jev reste désactivé tant que vous ne l’activez pas dans Réglages → Outils plus rapides (Jev).',
  local: 'Cet ordinateur',
  localAbout:
    'Un modèle que vous faites tourner vous-même, par exemple avec Ollama ou LM Studio. Rien ne quitte cet ordinateur et cela ne coûte rien. Un petit modèle suffit.',
  localModel: 'Modèle sur cet ordinateur',
  localPick: 'Choisissez un modèle. La liste montre ceux installés ici.',
  localStopped:
    'Aucun serveur de modèles ne répond à {url}. Lancez Ollama ou LM Studio, puis rouvrez cette page.',
  localNone:
    'Le serveur de modèles tourne, mais n’a pas encore de modèle. Récupérez-en un d’abord, par exemple avec « ollama pull qwen3:1.7b ».',
  localHostHint:
    'Vide, {default} est utilisé. Uniquement des adresses de cet ordinateur. LM Studio : http://localhost:1234/v1',
  primary: 'Fournisseur',
  standby: 'Fournisseur de secours',
  none: 'Aucun',
  model: 'Modèle {route}',
  noKey: 'Pas encore de clé pour ce fournisseur.',
  invalid:
    'Les réglages de Jev dans config.yaml ne sont pas valides ({why}), il est donc désactivé. Corrigez-les, ou lancez « regent config unset gatekeeper » dans un terminal.',
  apply: 'Appliquer',
  advanced: '{route} : serveur personnalisé (avancé)',
  baseUrl: 'URL de base',
  baseUrlHint: 'Vide, {default} est utilisé. HTTPS seulement (ou http vers cet ordinateur). Tapez « default » pour réinitialiser.',
  test: 'Tester la connexion',
  testHint: 'Envoie une phrase inventée, aucune de vos données, et indique qui a répondu.',
  testButton: 'Tester',
  testing: 'Test en cours…',
  testOk: '{route} a répondu en tant que {model} en {ms} ms',
  testFailed: 'Échec du test : {why}',
  reasons: {
    no_key: 'Aucune clé pour Jev. Ajoutez la clé TypeSafe ou une clé OpenRouter ci-dessus.',
    breaker: 'Toutes les routes sont en pause après des échecs récents. Réessayez dans une minute.',
    busy: 'Jev a demandé à Regent de ralentir. Réessayez dans un instant.',
    timeout: 'Pas de réponse à temps.',
    budget: 'Le budget du jour pour Jev est épuisé.',
    rate_limit: 'La limite par minute propre à Regent est atteinte.',
    off: 'REGENT_GATEKEEPER=off est défini sur cet ordinateur.',
  },
} as const;

export const gatekeeperPanel = {
  title: 'Outils plus rapides (Jev)',
  description:
    'Jev, un modèle de décision rapide, dit de quels outils une question a besoin pendant que Regent y travaille déjà. Vous pouvez aussi le régler avec « regent gatekeeper » dans un terminal.',
  modeLabel: 'Utiliser Jev',
  voiceAbout:
    'Peut charger plus tôt les outils d’une question, dans Butler et Regent partout. Désactivé tant que vous ne l’activez pas. Non utilisé avec les modèles d’IA en direct.',
  voiceOpen: 'Régler Jev',
  modes: {
    off: { name: 'Désactivé', about: 'Rien n’est envoyé à Jev.' },
    shadow: {
      name: 'Observer',
      about: 'Jev est consulté à chaque question et ses réponses sont notées. Regent travaille exactement comme avant.',
    },
    on: {
      name: 'Activé',
      about: 'Quand Jev dit qu’une question a besoin d’un outil pas encore chargé, Regent le charge aussitôt.',
    },
  },
  callsLabel: 'L’utiliser en appel',
  callsAbout: 'Butler et Regent partout. Le début de chaque question que vous y posez va aussi à Jev.',
  callsNeedMode: 'Butler et Regent partout. Choisissez d’abord Observer ou Activé.',
  consentTitle: 'Avant de l’activer',
  agree: 'Accepter et activer',
  cancel: 'Plus tard',
  whereTitle: 'Où tourne Jev',
  healthTitle: 'État',
  route: 'Route',
  noKey: 'Pas encore de clé, ajoutez-en une dans Clés API',
  here: 'Il tourne sur cet ordinateur, donc rien n’en sort.',
  noModel: 'Pas encore de modèle, choisissez-en un plus haut',
  paused: 'En pause après des échecs',
  today: 'Aujourd’hui',
  todayLine: '{decisions} décisions, {fallbacks} non utilisées.{speed} {spend} dépensés.',
  typically: ' En général {ms} ms.',
  spent: '{spent} sur {budget}',
  recentTitle: 'Décisions récentes',
  recentNone: 'Aucune pour l’instant. Choisissez Observer ou Activé, puis posez une question à Regent.',
  refresh: 'Actualiser',
  fellBack: 'non utilisée ({why})',
  late: 'a répondu, trop tard',
  answered: 'a répondu',
  killSwitch: 'REGENT_GATEKEEPER=off est défini sur cet ordinateur, il reste donc désactivé.',
  drift: 'Jev a répondu en tant que {model}, pas la version fixée.',
  speed:
    'Regent n’attend jamais Jev. Une question qui demande un outil en plus (météo, rappels, documents) gagne une étape ; les autres prennent autant de temps qu’avant.',
} as const;
