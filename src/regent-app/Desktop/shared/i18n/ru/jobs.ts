import { form, many } from './plural';

const ENDS: Record<string, string> = { stuck: 'застряла',
  finished: 'готова', failed: 'не удалась', timed_out: 'не уложилась в срок', cancelled: 'остановлена', interrupted: 'прервана',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? state.replace('_', ' ');
const agents = (n: number): string => many(n, 'агент', 'агента', 'агентов');

export const jobs = {
  jobs: {
    running: (n: number): string => `В работе: ${many(n, 'задача', 'задачи', 'задач')}`,
    openChat: 'Открыть чат, который её запустил',
    working: 'Для этого чата работает фоновая задача',
    step: (n: number): string => many(n, 'шаг', 'шага', 'шагов'),
    starting: 'Запуск',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))} с`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes} мин`;
      return `${Math.floor(minutes / 60)} ч ${minutes % 60} мин`;
    },
    view: 'Посмотреть',
    cancel: 'Стоп',
    cancelLabel: (label: string): string => `Остановить задачу: ${label}`,
    cancelling: 'Остановка…',
    pause: 'Пауза',
    pauseLabel: (label: string): string => `Поставить задачу на паузу: ${label}`,
    resume: 'Продолжить',
    resumeLabel: (label: string): string => `Продолжить задачу: ${label}`,
    pausing: 'Пауза после этого шага',
    paused: 'На паузе',
    tell: 'Сказать',
    tellLabel: (label: string): string => `Сказать задаче: ${label}`,
    tellHint: 'Что ей передать?',
    send: 'Отправить',
    told: 'Отправлено. Будет прочитано перед следующим шагом.',
    tellFailed: 'Не отправлено. Возможно, задача только что закончилась.',
    cardLabel: (label: string): string => `Фоновая задача: ${label}`,
    workTitle: (label: string): string => `${label} · фоновая задача`,
    readOnly: 'Только чтение. Задача продолжается, пока вы смотрите.',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} вернёт файлы, записанные файловыми инструментами. Изменения через терминал пока не отслеживаются.`,
    close: 'Закрыть',
    closeTitle: 'Закрыть Regent?',
    closeWarning: (n: number): string =>
      `В работе ${many(n, 'задача', 'задачи', 'задач')}. Если закрыть Regent, ${n === 1 ? 'она остановится' : 'они остановятся'} (с пометкой «${n === 1 ? 'прервана' : 'прерваны'}»).`,
    keepOpen: 'Отмена',
    closeAnyway: 'Закрыть',
    closeUnsaved: (files: string): string => `Ещё не сохранено и пропадёт при закрытии: ${files}.`,
    /** A job waits for a yes or an answer. */
    needsYou: 'Ждёт вашего ответа',
    notifyTitle: (state: string): string => `Фоновая задача ${ended(state)}`,
    noWork: 'Шагов пока нет. Задача ещё не использовала инструменты.',
    loadFailed: (message: string): string => `Не удалось загрузить ход задачи: ${message}`,
    agents,
    mapTitle: 'Карта агентов',
    mapOpen: (n: number): string => `Карта агентов: для этого чата ${form(n, 'работает', 'работают', 'работают')} ${agents(n)}`,
    main: 'Этот чат',
    mainWorking: 'Работает',
    mainIdle: 'Ждёт вас',
    queued: 'В очереди',
    stateWorking: 'Работает',
    last: 'Последний шаг',
    openAgent: (label: string): string => `Открыть ${label}`,
    back: 'Назад',
    stopAgent: 'Остановить',
  },
} as const;
