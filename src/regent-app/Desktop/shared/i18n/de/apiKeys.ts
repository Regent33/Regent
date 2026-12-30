import { gatekeeperKeys } from './gatekeeper';
import { keyMigration } from './keyMigration';

export const apiKeys = {
  odd: 'Das sieht nicht nach einem Schlüssel dieses Anbieters aus. Noch einmal speichern, um ihn trotzdem zu behalten.',
  title: 'API-Schlüssel',
  llmHeading: 'LLM-Anbieter',
  localHeading: 'KI lokal und auf eigenen Servern',
  searchHeading: 'Suche',
  speechHeading: 'Sprache',
  visionHeading: 'Bild- und Videoanalyse',
  imageHeading: 'Anbieter für Bilder',
  videoHeading: 'Anbieter für Videos',
  integrationsHeading: 'Integrationen und Automatisierung',
  gatekeeperHeading: 'Schnellere Tools (Jev)',
  gatekeeper: gatekeeperKeys,
  keyMigration,
  mediaCredentialNote:
    'Regent macht Bilder mit OpenRouter, OpenAI und Higgsfield und Clips mit OpenRouter und Higgsfield. Wähle unter Bild, Video, Ton. Die anderen Schlüssel werden vorerst nur gespeichert.',
  moreKeys: 'weitere Schlüssel',
  empty: 'Keine Schlüssel von Anbietern gefunden',
  set: 'Da',
  unset: 'Fehlt',
  replace: 'Ersetzen',
  remove: 'Entfernen',
  addKey: 'Eintragen',
  save: 'Speichern',
  cancel: 'Abbrechen',
  placeholder: 'Schlüssel einfügen…',
  removeAsk: 'Diesen Schlüssel entfernen?',
  check: {
    button: 'Prüfen',
    left: 'Funktioniert. Von seinem eigenen Limit von {limit} sind {left} übrig.',
    noLimit: 'Funktioniert. Er hat kein eigenes Limit.',
    usedUp: 'Sein eigenes Limit von {limit} ist aufgebraucht. Erhöhe es auf openrouter.ai/settings/keys.',
    refused: 'Abgelehnt: OpenRouter kennt diesen Schlüssel nicht.',
  },
};
