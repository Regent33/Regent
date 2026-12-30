import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: 'Können, das Regent nutzt, wenn eine Aufgabe es braucht, und die Tools, die er verwenden kann.',
    skillsTitle: 'Fähigkeiten',
    toolsetsTitle: 'Werkzeuge',
    connectorsTitle: 'Konnektoren',
    skillsEmpty: 'Noch keine Fähigkeiten',
    toolsEmpty: 'Keine Tools verfügbar',
    noMatches: 'Hier passt nichts',
    searchLabel: 'Fähigkeiten, Tools und Konnektoren suchen',
    searchPlaceholder: 'Suchen…',
    chipAll: 'Alle',
    groupOther: 'Andere',
    groupEveryday: 'Alltag',
    groupCoding: 'Programmieren',
  },
} as const;
