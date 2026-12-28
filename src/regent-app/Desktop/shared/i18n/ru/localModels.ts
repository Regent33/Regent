import { many } from './plural';

export const localModels = {
  title: 'Локальные модели',
  hint: 'Серверы, которые вы запускаете на этом компьютере. Ключ не нужен: Regent обращается к ним напрямую.',
  noKey: 'Без ключа',
  baseUrlLabel: 'Базовый URL',
  save: 'Сохранить',
  add: 'Добавить',
  added: 'Добавлено',
  refresh: 'Ещё раз',
  steps: [
    'Скачайте Ollama и откройте. Это бесплатно.',
    'Выберите в окне Ollama модель и напишите ей один раз. Тогда она скачается сама.',
    'Вернитесь сюда и нажмите «Ещё раз», затем «Добавить».',
  ],
  getOllama: 'Скачать Ollama',
  others: 'Другие серверы',
  badAddress: 'Адрес неверный. Он выглядит так: http://localhost:11434',
  checking: 'Проверка…',
  addOption: (label: string): string => `${label} · добавить`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} не работает по адресу ${url}. Запустите командой \`${start}\`.`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} работает, но не сообщает о моделях. Загрузите модель и проверьте ещё раз.`
      : `${name} работает, но моделей пока нет. Чтобы получить модель: \`${load}\`.`,
  models: (n: number): string => many(n, 'модель', 'модели', 'моделей'),
  keys: {
    looksLike: (shape: string): string => `Выглядит так: ${shape}`,
    getKey: 'Получить ключ',
    noPrefix: 'Без постоянного начала',
    local: 'Только если вы задали ключ на своём сервере. Большинству он не нужен.',
    notes: {
      OLLAMA_API_KEY: 'Только для облачного сервиса Ollama (ollama.com). Локальной Ollama на этом компьютере ключ не нужен.',
      HIGGSFIELD_API_KEY: 'Две части через двоеточие: сначала ID ключа, затем секрет, который к нему прилагался.',
    } as Record<string, string>,
  },
} as const;
