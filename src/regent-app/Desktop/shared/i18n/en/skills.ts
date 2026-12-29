import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: 'Know-how Regent picks up when a task needs it, and the tools he can use.',
    skillsTitle: 'Skills',
    toolsetsTitle: 'Tools',
    connectorsTitle: 'Connectors',
    skillsEmpty: 'No skills yet',
    toolsEmpty: 'No tools available',
    noMatches: 'No matches on this tab',
    searchLabel: 'Search skills, tools and connectors',
    searchPlaceholder: 'Search…',
    chipAll: 'All',
    groupOther: 'Other',
    groupEveryday: 'Everyday',
    groupCoding: 'Programming',
  },
} as const;
