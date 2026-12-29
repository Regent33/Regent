import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: 'タスクに必要なときに Regent が使う知識と、使えるツールです。',
    skillsTitle: 'スキル',
    toolsetsTitle: 'ツール',
    connectorsTitle: 'コネクター',
    skillsEmpty: 'スキルはまだありません',
    toolsEmpty: '使えるツールはありません',
    noMatches: 'このタブに一致なし',
    searchLabel: 'スキル、ツール、コネクターを検索',
    searchPlaceholder: '検索…',
    chipAll: 'すべて',
    groupOther: 'その他',
    groupEveryday: '日常',
    groupCoding: 'プログラミング',
  },
} as const;
