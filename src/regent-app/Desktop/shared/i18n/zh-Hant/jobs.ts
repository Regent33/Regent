const ENDS: Record<string, string> = { stuck: '卡住了',
  finished: '已完成', failed: '失敗', timed_out: '逾時', cancelled: '已停止', interrupted: '已中斷',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? ` ${state.replace('_', ' ')}`;

export const jobs = {
  jobs: {
    running: (n: number): string => `${n} 個工作執行中`,
    openChat: '開啟啟動它的對話',
    working: '有背景工作正在為這個對話執行',
    step: (n: number): string => `${n} 個步驟`,
    starting: '啟動中',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))} 秒`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes} 分`;
      return `${Math.floor(minutes / 60)} 小時 ${minutes % 60} 分`;
    },
    view: '查看過程',
    cancel: '停止',
    cancelLabel: (label: string): string => `停止工作：${label}`,
    cancelling: '停止中…',
    pause: '暫停',
    pauseLabel: (label: string): string => `暫停工作：${label}`,
    resume: '繼續',
    resumeLabel: (label: string): string => `繼續工作：${label}`,
    pausing: '這個步驟完成後暫停',
    paused: '已暫停',
    tell: '告訴它',
    tellLabel: (label: string): string => `告訴它一件事：${label}`,
    tellHint: '告訴它一件事',
    send: '傳送',
    told: '已傳送。它會在下一個步驟之前讀到。',
    tellFailed: '沒有傳送。工作可能剛剛結束。',
    cardLabel: (label: string): string => `背景工作：${label}`,
    workTitle: (label: string): string => `${label} · 背景工作`,
    readOnly: '唯讀。你查看時，工作會繼續進行。',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} 會還原它用檔案工具寫入的檔案。透過終端機做的變更目前還不會記錄。`,
    close: '關閉',
    closeTitle: '關閉 Regent？',
    closeWarning: (n: number): string => `有 ${n} 個工作正在執行。關閉 Regent 會停止它們（會顯示為已中斷）。`,
    keepOpen: '取消',
    closeAnyway: '關閉',
    closeUnsaved: (files: string): string => `尚未儲存，關閉後會遺失：${files}。`,
    /** A job waits for a yes or an answer. */
    needsYou: '需要你的回答',
    notifyTitle: (state: string): string => `背景工作${ended(state)}`,
    noWork: '還沒有步驟。工作還沒有使用工具。',
    loadFailed: (message: string): string => `無法載入工作的進展：${message}`,
    agents: (n: number): string => `${n} 個代理`,
    mapTitle: '代理圖',
    mapOpen: (n: number): string => `代理圖：${n} 個代理正在為這個對話工作`,
    main: '這個對話',
    mainWorking: '工作中',
    mainIdle: '等你開口',
    queued: '排隊中',
    stateWorking: '工作中',
    last: '上一個步驟',
    openAgent: (label: string): string => `開啟 ${label}`,
    back: '返回',
    stopAgent: '停止代理',
  },
} as const;
