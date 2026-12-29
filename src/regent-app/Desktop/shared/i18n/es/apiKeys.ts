import { gatekeeperKeys } from './gatekeeper';
import { keyMigration } from './keyMigration';

export const apiKeys = {
  odd: 'Eso no parece una clave de este proveedor. Guarda otra vez para conservarla igualmente.',
  title: 'Claves API',
  llmHeading: 'Proveedores de LLM',
  localHeading: 'IA local y propia',
  searchHeading: 'Búsqueda',
  speechHeading: 'Voz',
  visionHeading: 'Análisis de imagen y vídeo',
  imageHeading: 'Proveedores de imágenes',
  videoHeading: 'Proveedores de vídeo',
  integrationsHeading: 'Integraciones y automatización',
  gatekeeperHeading: 'Herramientas más rápidas (Jev)',
  gatekeeper: gatekeeperKeys,
  keyMigration,
  mediaCredentialNote:
    'Regent hace imágenes con OpenRouter, OpenAI y Higgsfield, y clips con OpenRouter y Higgsfield. Elige uno en Imagen, vídeo, sonido. Las demás claves, por ahora, solo se guardan.',
  moreKeys: 'claves más',
  empty: 'No hay claves de proveedores',
  set: 'Puesta',
  unset: 'Falta',
  replace: 'Cambiar',
  remove: 'Quitar',
  addKey: 'Añadir',
  save: 'Guardar',
  cancel: 'Cancelar',
  placeholder: 'Pega la clave…',
  removeAsk: '¿Quitar esta clave?',
  check: {
    button: 'Comprobar',
    left: 'Funciona. Quedan {left} de su propio límite de {limit}.',
    noLimit: 'Funciona. No tiene un límite propio.',
    usedUp: 'Su propio límite de {limit} está agotado. Súbelo en openrouter.ai/settings/keys.',
    refused: 'Rechazada: OpenRouter no conoce esta clave.',
  },
};
