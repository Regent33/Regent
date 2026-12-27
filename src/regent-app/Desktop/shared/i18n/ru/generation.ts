export const generation = {
  title: 'Картинки, видео, звук',
  description:
    'Кто делает картинки, видеоклипы с ИИ, музыку и звуки. То, что работает на вашем компьютере, бесплатно и не требует интернета. Онлайн-сервисы стоят денег, поэтому Regent сначала показывает цену и спрашивает, даже в режиме «Авто». Видео из Regent Create ничего не стоят и не требуют этих настроек.',
  image: 'Картинки',
  video: 'Видеоклипы с ИИ',
  audio: 'Музыка и звуки',
  provider: 'Провайдер',
  providers: {
    '': 'Каждый раз спрашивать',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI (бесплатно, на вашем компьютере)',
    webui: 'Stable Diffusion WebUI (бесплатно, на вашем компьютере)',
    localai: 'LocalAI (бесплатно, на вашем компьютере)',
    custom: 'Свой адрес',
  },
  model: 'Модель',
  modelHint: 'Точное название из списка моделей провайдера.',
  modelPlaceholder: 'автор/модель',
  running: 'Работает по адресу {address}.',
  notRunning: 'Не запущено.',
  example: 'напр. {name}',
  checkAgain: 'Ещё раз',
  own: {
    comfyui: {
      model: 'Workflow',
      modelHint:
        'В ComfyUI выберите Export (API), напишите {{prompt}} там, где должен быть текст ({{lyrics}} для слов песни), и сохраните файл .json в папке workflows внутри папки Regent (.regent). Здесь введите имя файла без .json.',
      addressHint: 'Оставьте пустым, если ComfyUI работает на этом компьютере по обычному адресу.',
    },
    webui: {
      model: 'Чекпойнт',
      modelHint: 'Название, которое показывает окно WebUI. Forge и SD.Next тоже подходят.',
      addressHint:
        'Запустите WebUI с --api. Оставьте пустым, если она работает на этом компьютере по обычному адресу.',
    },
    localai: {
      model: 'Модель',
      modelHint: 'Название модели, которую вы для этого установили в LocalAI.',
      addressHint: 'Оставьте пустым, если LocalAI работает на этом компьютере по обычному адресу.',
    },
  },
  address: 'Адрес',
  addressHint:
    'Сервер, который принимает запросы картинок в формате OpenAI. Если ему нужен ключ, сохраните его в разделе «Ключи API», «Провайдеры картинок».',
  keysTitle: 'Ключи',
  apply: 'Применить',
} as const;
