import { gatekeeperKeys } from './gatekeeper';
import { keyMigration } from './keyMigration';

export const apiKeys = {
  odd: 'Mukhang hindi ito key ng provider na ito. I-save ulit para itago pa rin.',
  title: 'Mga API key',
  llmHeading: 'Mga LLM provider',
  localHeading: 'Lokal at self-hosted na AI',
  searchHeading: 'Paghahanap',
  speechHeading: 'Pagsasalita',
  visionHeading: 'Pagsusuri ng larawan at video',
  imageHeading: 'Mga provider ng larawan',
  videoHeading: 'Mga provider ng video',
  integrationsHeading: 'Mga integration at automation',
  gatekeeperHeading: 'Mas mabilis na tool (Jev)',
  gatekeeper: gatekeeperKeys,
  keyMigration,
  mediaCredentialNote:
    'Gumagawa si Regent ng larawan gamit ang OpenRouter, OpenAI at Higgsfield, at ng clip gamit ang OpenRouter at Higgsfield. Pumili ng isa sa Larawan, video, tunog. Naka-save lang muna ang ibang key.',
  moreKeys: 'pang key',
  empty: 'Walang nakitang provider key',
  set: 'Naka-set',
  unset: 'Wala pa',
  replace: 'Palitan',
  remove: 'Alisin',
  addKey: 'Magdagdag',
  save: 'I-save',
  cancel: 'Cancel',
  placeholder: 'I-paste ang key…',
  removeAsk: 'Alisin ang key na ito?',
  check: {
    button: 'Suriin',
    left: 'Gumagana. {left} pa ang natitira sa sarili nitong limit na {limit}.',
    noLimit: 'Gumagana. Wala itong sariling limit.',
    usedUp: 'Ubos na ang sarili nitong limit na {limit}. Taasan ito sa openrouter.ai/settings/keys.',
    refused: 'Tinanggihan: hindi kilala ng OpenRouter ang key na ito.',
  },
};
