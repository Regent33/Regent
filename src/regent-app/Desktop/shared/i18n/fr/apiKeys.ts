import { gatekeeperKeys } from './gatekeeper';
import { keyMigration } from './keyMigration';

export const apiKeys = {
  odd: 'Cela ne ressemble pas à une clé de ce fournisseur. Enregistrez encore une fois pour la garder quand même.',
  title: 'Clés API',
  llmHeading: 'Fournisseurs LLM',
  localHeading: 'IA locale et auto-hébergée',
  searchHeading: 'Recherche',
  speechHeading: 'Voix',
  visionHeading: 'Analyse d’images et de vidéos',
  imageHeading: 'Fournisseurs d’images',
  videoHeading: 'Fournisseurs de vidéos',
  integrationsHeading: 'Intégrations et automatisation',
  gatekeeperHeading: 'Outils plus rapides (Jev)',
  gatekeeper: gatekeeperKeys,
  keyMigration,
  mediaCredentialNote:
    'Regent fait des images avec OpenRouter, OpenAI et Higgsfield, et des clips avec OpenRouter et Higgsfield. Choisissez dans Image, vidéo, son. Les autres clés sont seulement gardées pour l’instant.',
  moreKeys: 'autres clés',
  empty: 'Aucune clé de fournisseur',
  set: 'Présente',
  unset: 'Absente',
  replace: 'Remplacer',
  remove: 'Retirer',
  addKey: 'Ajouter',
  save: 'Enregistrer',
  cancel: 'Annuler',
  placeholder: 'Collez la clé…',
  removeAsk: 'Supprimer cette clé ?',
  check: {
    button: 'Vérifier',
    left: 'Elle fonctionne. Il reste {left} de sa propre limite de {limit}.',
    noLimit: 'Elle fonctionne. Elle n’a pas de limite propre.',
    usedUp: 'Sa propre limite de {limit} est épuisée. Augmentez-la sur openrouter.ai/settings/keys.',
    refused: 'Refusée : OpenRouter ne connaît pas cette clé.',
  },
};
