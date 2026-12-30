import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: '工作需要時 Regent 會用上的本領，以及他能使用的工具。',
    skillsTitle: '技能',
    toolsetsTitle: '工具',
    connectorsTitle: '連接器',
    skillsEmpty: '還沒有技能',
    toolsEmpty: '沒有可用的工具',
    noMatches: '這個分頁沒有符合項目',
    searchLabel: '搜尋技能、工具和連接器',
    searchPlaceholder: '搜尋…',
    chipAll: '全部',
    groupOther: '其他',
    groupEveryday: '日常',
    groupCoding: '程式開發',
  },
} as const;
