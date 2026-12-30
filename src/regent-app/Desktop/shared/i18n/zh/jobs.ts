const ENDS: Record<string, string> = { stuck: '遇到阻碍',
  finished: '已完成', failed: '失败', timed_out: '超时', cancelled: '已停止', interrupted: '已中断',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? ` ${state.replace('_', ' ')}`;

export const jobs = {
  jobs: {
    running: (n: number): string => `${n} 个任务运行中`,
    openChat: '打开启动它的对话',
    working: '有后台任务正在为这个对话工作',
    step: (n: number): string => `${n} 步`,
    starting: '正在启动',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))} 秒`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes} 分`;
      return `${Math.floor(minutes / 60)} 小时 ${minutes % 60} 分`;
    },
    view: '查看过程',
    cancel: '停止',
    cancelLabel: (label: string): string => `停止任务：${label}`,
    cancelling: '正在停止…',
    pause: '暂停',
    pauseLabel: (label: string): string => `暂停任务：${label}`,
    resume: '继续',
    resumeLabel: (label: string): string => `继续任务：${label}`,
    pausing: '这一步完成后暂停',
    paused: '已暂停',
    tell: '告诉它',
    tellLabel: (label: string): string => `告诉它一件事：${label}`,
    tellHint: '告诉它一件事',
    send: '发送',
    told: '已发送。它会在下一步之前读到。',
    tellFailed: '没有发送。任务可能刚刚结束。',
    cardLabel: (label: string): string => `后台任务：${label}`,
    workTitle: (label: string): string => `${label} · 后台任务`,
    readOnly: '只读。你查看时，任务会继续进行。',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} 会还原它用文件工具写入的文件。通过终端做的更改暂时还不会记录。`,
    close: '关闭',
    closeTitle: '关闭 Regent？',
    closeWarning: (n: number): string => `有 ${n} 个任务正在运行。关闭 Regent 会停止它们（会显示为已中断）。`,
    keepOpen: '取消',
    closeAnyway: '关闭',
    closeUnsaved: (files: string): string => `尚未保存，关闭后会丢失：${files}。`,
    /** A job waits for a yes or an answer. */
    needsYou: '需要你的回答',
    notifyTitle: (state: string): string => `后台任务${ended(state)}`,
    noWork: '还没有步骤。任务还没有使用工具。',
    loadFailed: (message: string): string => `无法加载任务的进展：${message}`,
    agents: (n: number): string => `${n} 个智能体`,
    mapTitle: '智能体图',
    mapOpen: (n: number): string => `智能体图：${n} 个智能体正在为这个对话工作`,
    main: '这个对话',
    mainWorking: '工作中',
    mainIdle: '等你发话',
    queued: '排队中',
    stateWorking: '工作中',
    last: '上一步',
    openAgent: (label: string): string => `打开 ${label}`,
    back: '返回',
    stopAgent: '停止智能体',
  },
} as const;
