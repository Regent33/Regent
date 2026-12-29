import { gatekeeperKeys } from './gatekeeper';
import { keyMigration } from './keyMigration';

export const apiKeys = {
  odd: 'Это не похоже на ключ этого провайдера. Нажмите «Сохранить» ещё раз, чтобы всё равно оставить его.',
  title: 'Ключи API',
  llmHeading: 'Провайдеры LLM',
  localHeading: 'ИИ на своих серверах',
  searchHeading: 'Поиск',
  speechHeading: 'Речь',
  visionHeading: 'Анализ картинок и видео',
  imageHeading: 'Провайдеры картинок',
  videoHeading: 'Провайдеры видео',
  integrationsHeading: 'Интеграции и автоматизация',
  gatekeeperHeading: 'Быстрые инструменты (Jev)',
  gatekeeper: gatekeeperKeys,
  keyMigration,
  mediaCredentialNote:
    'Regent делает картинки через OpenRouter, OpenAI и Higgsfield, а клипы через OpenRouter и Higgsfield. Выберите в разделе «Картинки, видео, звук». Остальные ключи пока просто хранятся.',
  moreKeys: 'в запасе',
  empty: 'Ключей провайдеров не найдено',
  set: 'Есть',
  unset: 'Нет',
  replace: 'Заменить',
  remove: 'Убрать',
  addKey: 'Добавить',
  save: 'Сохранить',
  cancel: 'Отмена',
  placeholder: 'Вставьте ключ…',
  removeAsk: 'Удалить этот ключ?',
  check: {
    button: 'Проверить',
    left: 'Работает. Из собственного лимита {limit} осталось {left}.',
    noLimit: 'Работает. Собственного лимита у него нет.',
    usedUp: 'Собственный лимит {limit} исчерпан. Повысьте его на openrouter.ai/settings/keys.',
    refused: 'Отклонён: OpenRouter не знает этот ключ.',
  },
};
