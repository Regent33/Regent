export const appearance = {
  title: 'Внешний вид',
  description: 'Как Regent выглядит на этом устройстве.',
  language: { label: 'Язык', hint: 'Язык приложения. Сам Regent отвечает на вашем.', system: 'Как в системе' },
  themeLabel: 'Тема',
  themes: { light: 'Светлая', dark: 'Тёмная', system: 'Как в системе' },
  call: {
    label: 'Во время звонка с Butler',
    hint: 'Что вы видите, пока разговариваете вдвоём.',
    options: { face: (name: string) => `${name} из точек`, voice: 'Голос' },
  },
  who: {
    label: 'Персонаж Butler',
    hint: 'У Regent мужское лицо и голос, у Ruth женские.',
    options: { him: 'Regent', her: 'Ruth' },
  },
  glass: { label: 'Матовое стекло', hint: 'Рабочий стол мягко просвечивает через боковые панели.' },
  picture: {
    label: 'Портрет Regent',
    hint: 'Рядом с именем, вверху слева.',
    options: { glasses: 'Очки', icon: 'Значок App' },
  },
  foldOnCalls: {
    label: 'Скрывать левую панель при звонках',
    hint: 'Butler получает всё окно. Кнопка вверху слева возвращает панель.',
  },
  newChats: {
    label: (name: string) => `${name} из точек в новых чатах`,
    hint: 'Выглядывает из-за нижнего края страницы.',
  },
  dots: {
    label: 'Точки',
    hint: 'Живые точки следуют за указателем и идут волнами, пока Regent работает. Если их выключить, Regent из точек тоже скроется.',
    options: { lively: 'Живые', still: 'Спокойные', off: 'Выкл.' },
  },
} as const;
