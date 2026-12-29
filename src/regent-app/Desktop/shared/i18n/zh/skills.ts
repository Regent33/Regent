import { skillNames } from './skillNames';
import { toolAbout, toolGroups } from './toolAbout';

export const skills = {
  skills: {
    names: skillNames,
    toolAbout,
    toolGroups,
    about: '任务需要时 Regent 会用上的本领，以及他能使用的工具。',
    skillsTitle: '技能',
    toolsetsTitle: '工具',
    connectorsTitle: '连接器',
    skillsEmpty: '还没有技能',
    toolsEmpty: '没有可用的工具',
    noMatches: '此标签页没有匹配',
    searchLabel: '搜索技能、工具和连接器',
    searchPlaceholder: '搜索…',
    chipAll: '全部',
    groupOther: '其他',
    groupEveryday: '日常',
    groupCoding: '编程',
  },
} as const;
