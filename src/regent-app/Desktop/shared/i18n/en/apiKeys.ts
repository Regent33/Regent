import { gatekeeperKeys } from './gatekeeper';
import { keyMigration } from './keyMigration';

// The words on the API keys page.
export const apiKeys = {
  odd: 'That doesn’t look like a key for this provider. Save again to keep it anyway.',
  title: 'API keys',
  llmHeading: 'LLM providers',
  localHeading: 'Local & self-hosted AI',
  searchHeading: 'Search',
  speechHeading: 'Speech',
  visionHeading: 'Vision & video analysis',
  imageHeading: 'Image generation providers',
  videoHeading: 'Video generation providers',
  integrationsHeading: 'Integrations & automation',
  gatekeeperHeading: 'Faster tools (Jev)',
  gatekeeper: gatekeeperKeys,
  keyMigration,
  mediaCredentialNote:
    'Regent makes pictures with OpenRouter, OpenAI and Higgsfield, and clips with OpenRouter and Higgsfield. Choose one in Image, video, sound. The other keys are only stored for now.',
  moreKeys: 'more keys',
  empty: 'No provider keys found',
  set: 'Set',
  unset: 'Not set',
  replace: 'Replace',
  remove: 'Remove',
  addKey: 'Add key',
  save: 'Save',
  cancel: 'Cancel',
  placeholder: 'Paste key…',
  removeAsk: 'Remove this key?',
  check: {
    button: 'Check',
    left: 'Works. {left} of its own {limit} limit is left.',
    noLimit: 'Works. It has no limit of its own.',
    usedUp: 'Its own {limit} limit is used up. Raise it at openrouter.ai/settings/keys.',
    refused: 'Refused: OpenRouter does not know this key.',
  },
};
