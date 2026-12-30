import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: 'Le savoir-faire que Regent utilise quand une tâche le demande, et les outils dont il dispose.',
    skillsTitle: 'Compétences',
    toolsetsTitle: 'Outils',
    connectorsTitle: 'Connecteurs',
    skillsEmpty: 'Aucune compétence',
    toolsEmpty: 'Aucun outil disponible',
    noMatches: 'Rien dans cet onglet',
    searchLabel: 'Chercher compétences, outils et connecteurs',
    searchPlaceholder: 'Rechercher…',
    chipAll: 'Tout',
    groupOther: 'Autres',
    groupEveryday: 'Au quotidien',
    groupCoding: 'Programmation',
  },
} as const;
