import { library } from './library';
import { many } from './plural';

export const graph = {
  graph: {
    title: 'Граф знаний',
    open: 'Открыть граф знаний',
    close: 'Закрыть граф знаний',
    views: { label: 'Что показать', memory: 'Память', timeline: 'Хроника', library: 'Библиотека' },
    timeline: {
      label: 'Что Regent узнал, по дням',
      count: (things: number) => `Узнано: ${things.toLocaleString('ru')}`,
      today: 'Сегодня',
      yesterday: 'Вчера',
    },
    memory: {
      count: (memories: number, links: number) =>
        `${many(memories, 'воспоминание', 'воспоминания', 'воспоминаний')}, ${many(links, 'связь', 'связи', 'связей')}`,
      empty: 'Воспоминаний пока нет',
      emptyHint: 'Расскажите Regent то, что стоит запомнить. Оно появится здесь рядом с тем, к чему относится.',
      error: 'Не удалось загрузить граф знаний',
      canvasLabel: (memories: number) =>
        `Карта: ${many(memories, 'воспоминание', 'воспоминания', 'воспоминаний')}. Стрелки двигают её, плюс и минус меняют масштаб, 0 показывает всё. Чтобы открыть воспоминание, используйте поиск.`,
      search: { label: 'Поиск в памяти', none: 'Ничего не найдено' },
      panel: { label: 'О воспоминании', noLinks: 'Пока ни с чем не связано' },
    },
    library,
    emptyAction: 'Начать чат',
    retry: 'Ещё раз',
    zoomIn: 'Крупнее',
    zoomOut: 'Мельче',
    fit: 'Показать всё',
    kindsLabel: 'Виды воспоминаний',
    you: 'Вы',
    onlyKind: (kind: string) => `Показать только: ${kind}`,
    kinds: {
      memory: 'Память',
      user: 'О вас',
      episode: 'Разговор',
      entity: 'Человек или вещь',
      fact: 'Факт',
      goal: 'Цель',
      preference: 'Предпочтение',
      habit: 'Привычка',
      constraint: 'Ограничение',
      page: 'Страница',
      skill: 'Навык',
    } as Record<string, string>,
    search: {
      results: 'Найденное',
      found: (n: number, shown: number) =>
        n > shown ? `Первые ${shown} из ${n.toLocaleString('ru')}` : `Найдено: ${n.toLocaleString('ru')}`,
    },
    panel: {
      close: 'Закрыть',
      noContent: 'Подробностей нет',
      changeAbout: 'Изменить на странице агентов',
      relations: {
        similar_to: 'Похожие воспоминания',
        from_session: 'Из того же разговора',
        see_also: 'Связанные страницы',
        about_you: 'О вас',
      } as Record<string, string>,
    },
  },
} as const;
