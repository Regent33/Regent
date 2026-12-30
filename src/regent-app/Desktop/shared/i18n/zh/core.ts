export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: '为你效劳。',
    starters: [
      { label: '安排我的一周', text: '根据我的日历安排这一周' },
      { label: '笔记转 PDF', text: '把这些笔记做成一页 PDF' },
      { label: '盯着一个网页', text: '这个网页有变化时告诉我：' },
    ],
  },
  needsModel: {
    text: 'Regent 需要一个模型才能回答你。可以用服务商的模型，也可以用在这台电脑上运行的模型。',
    key: '添加密钥',
    local: '使用这台电脑',
    choose: '选择模型',
  },
  ui: {
    loading: '处理中',
    errorTitle: '出了点问题',
    stopped: '这个页面停止工作了',
    stoppedAbout: 'Regent 的其他部分照常运行。原因在日志里。',
    loadAgain: '重新加载',
    comingSoon: '这个页面在计划中，还没有做好。',
  },
  pages: {
    skills: '技能、工具和连接器',
    settings: '设置',
  },
  splash: {
    connecting: '正在连接',
  },
  media: {
    openSettings: '打开 Windows 设置',
    tryAgain: '重试',
    unnamed: {
      microphone: (n: number): string => `麦克风 ${n}`,
      camera: (n: number): string => `摄像头 ${n}`,
    },
    microphone: {
      blocked: 'Windows 阻止了麦克风。请打开麦克风访问权限和“允许桌面应用访问你的麦克风”，然后重试。',
      missing: '没有找到麦克风。请插上一个，或在“设置 → 语音”中另选一个。',
      busy: '另一个应用正在使用麦克风。请关闭它再试。',
      other: '麦克风无法启动。请重试，或在“设置 → 语音”中另选一个。',
      silent: '“{device}”没有传来声音。请在“设置 → 语音”中选择你的麦克风，或把它设为 Windows 的默认录音设备。',
    },
    camera: {
      blocked: 'Windows 阻止了摄像头。请打开摄像头访问权限和“允许桌面应用访问你的摄像头”，然后重试。',
      missing: '没有找到摄像头。请插上一个，或在“设置 → 语音”中另选一个。',
      busy: '另一个应用正在使用摄像头。请关闭它再试。',
      other: '摄像头无法启动。请重试，或在“设置 → 语音”中另选一个。',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: '选择时间',
    pickDay: '选择日期',
    hours: '小时',
    minutes: '分钟',
    hour: (h: string): string => `${h} 点`,
    minute: (m: number): string => `${m} 分`,
    half: '上午或下午',
    earlier: '上个月',
    later: '下个月',
    today: '今天',
  },
  contextMenu: {
    cut: '剪切',
    copy: '复制',
    paste: '粘贴',
    selectAll: '全选',
    failed: (action: string): string => `“${action}”失败。请检查选中内容或使用快捷键。`,
  },
} as const;
