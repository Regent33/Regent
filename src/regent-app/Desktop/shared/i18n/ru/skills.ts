import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: 'Умения, которые Regent применяет, когда они нужны задаче, и инструменты, которыми он может пользоваться.',
    skillsTitle: 'Навыки',
    toolsetsTitle: 'Инструменты',
    connectorsTitle: 'Коннекторы',
    skillsEmpty: 'Навыков пока нет',
    toolsEmpty: 'Инструментов нет',
    noMatches: 'Здесь ничего не найдено',
    searchLabel: 'Искать навыки, инструменты и коннекторы',
    searchPlaceholder: 'Поиск…',
    chipAll: 'Все',
    groupOther: 'Другое',
    groupEveryday: 'На каждый день',
    groupCoding: 'Программирование',
  },
} as const;
