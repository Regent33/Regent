import { skillNames } from './skillNames';

export const skills = {
  skills: {
    names: skillNames,
    about: 'Mga kaalamang ginagamit ni Regent kapag kailangan ng task, at ang mga tool na magagamit niya.',
    skillsTitle: 'Mga skill',
    toolsetsTitle: 'Mga tool',
    connectorsTitle: 'Mga connector',
    skillsEmpty: 'Wala pang skill',
    toolsEmpty: 'Walang magagamit na tool',
    noMatches: 'Walang tugma sa tab na ito',
    searchLabel: 'Maghanap ng skill, tool at connector',
    searchPlaceholder: 'Maghanap…',
    chipAll: 'Lahat',
    groupOther: 'Iba pa',
    groupEveryday: 'Pang-araw-araw',
    groupCoding: 'Pagpo-program',
  },
} as const;
