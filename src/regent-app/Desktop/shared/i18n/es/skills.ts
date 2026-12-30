import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: 'Lo que Regent sabe hacer cuando una tarea lo pide y las herramientas que puede usar.',
    skillsTitle: 'Habilidades',
    toolsetsTitle: 'Herramientas',
    connectorsTitle: 'Conectores',
    skillsEmpty: 'Aún no hay habilidades',
    toolsEmpty: 'No hay herramientas',
    noMatches: 'Nada coincide en esta pestaña',
    searchLabel: 'Buscar habilidades, herramientas y conectores',
    searchPlaceholder: 'Buscar…',
    chipAll: 'Todo',
    groupOther: 'Otros',
    groupEveryday: 'Día a día',
    groupCoding: 'Programación',
  },
} as const;
