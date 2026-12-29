export const localModels = {
  title: 'Modèles locaux',
  hint: 'Des serveurs que vous faites tourner sur ce PC. Pas besoin de clé : Regent leur parle directement.',
  noKey: 'Sans clé',
  baseUrlLabel: 'URL de base',
  save: 'Enregistrer',
  add: 'Ajouter',
  added: 'Ajouté',
  refresh: 'Revérifier',
  steps: [
    'Téléchargez Ollama et ouvrez-le. C’est gratuit.',
    'Choisissez un modèle dans sa fenêtre et écrivez-lui une fois. Il se télécharge alors tout seul.',
    'Revenez ici et cliquez sur « Revérifier », puis sur « Ajouter ».',
  ],
  getOllama: 'Télécharger Ollama',
  others: 'Autres serveurs',
  badAddress: 'Cette adresse n’est pas correcte. Elle ressemble à ceci : http://localhost:11434',
  checking: 'Vérification…',
  addOption: (label: string): string => `${label} · ajouter`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} ne tourne pas sur ${url}. Lancez-le avec \`${start}\`.`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} tourne mais n’annonce aucun modèle. Chargez-en un, puis revérifiez.`
      : `${name} tourne mais n’a pas encore de modèle. Pour en avoir un : \`${load}\`.`,
  models: (n: number): string => (n === 1 ? '1 modèle' : `${n} modèles`),
  keys: {
    looksLike: (shape: string): string => `Ressemble à ${shape}`,
    getKey: 'Obtenir une clé',
    noPrefix: 'Pas de préfixe fixe',
    local: 'Seulement si vous avez mis une clé sur votre propre serveur. La plupart n’en ont pas besoin.',
    notes: {
      OLLAMA_API_KEY: 'Seulement pour le service en ligne d’Ollama (ollama.com). Ollama local sur ce PC n’a pas besoin de clé.',
      HIGGSFIELD_API_KEY: 'Deux parties séparées par deux-points : l’ID de la clé, puis le secret fourni avec elle.',
    } as Record<string, string>,
  },
} as const;
