const ENDS: Record<string, string> = { stuck: '行き詰まり',
  finished: '完了', failed: '失敗', timed_out: '時間切れ', cancelled: '停止', interrupted: '中断',
};
/** How a job ended, in words; a state it doesn't know shows its own name. */
export const ended = (state: string): string => ENDS[state] ?? state.replace('_', ' ');

export const jobs = {
  jobs: {
    running: (n: number): string => `${n} 件のジョブを実行中`,
    openChat: '開始したチャットを開く',
    working: 'このチャットのためにバックグラウンドで作業中です',
    step: (n: number): string => `${n} 手順`,
    starting: '開始中',
    elapsed: (seconds: number): string => {
      if (seconds < 60) return `${Math.max(0, Math.floor(seconds))}秒`;
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return `${minutes}分`;
      return `${Math.floor(minutes / 60)}時間${minutes % 60}分`;
    },
    view: '作業を見る',
    cancel: '停止',
    cancelLabel: (label: string): string => `ジョブを停止：${label}`,
    cancelling: '停止中…',
    pause: '一時停止',
    pauseLabel: (label: string): string => `ジョブを一時停止：${label}`,
    resume: '再開',
    resumeLabel: (label: string): string => `ジョブを再開：${label}`,
    pausing: 'この手順のあとで一時停止',
    paused: '一時停止中',
    tell: '伝える',
    tellLabel: (label: string): string => `ジョブに伝える：${label}`,
    tellHint: '伝えたいことを入力',
    send: '送信',
    told: '送りました。次の手順の前に読みます。',
    tellFailed: '送れませんでした。ジョブがちょうど終わったのかもしれません。',
    cardLabel: (label: string): string => `バックグラウンドのジョブ：${label}`,
    workTitle: (label: string): string => `${label} · バックグラウンドのジョブ`,
    readOnly: '閲覧のみ。見ている間もジョブは続きます。',
    undoNote: (id: string): string =>
      `regent jobs undo ${id} で、ファイルツールで書いたファイルを元に戻せます。ターミナルでの変更はまだ記録されません。`,
    close: '閉じる',
    closeTitle: 'Regent を閉じますか？',
    closeWarning: (n: number): string => `${n} 件のジョブを実行中です。Regent を閉じると止まり、「中断」と表示されます。`,
    keepOpen: 'キャンセル',
    closeAnyway: '閉じる',
    closeUnsaved: (files: string): string => `まだ保存されておらず、閉じると失われます: ${files}。`,
    /** A job waits for a yes or an answer. */
    needsYou: '回答が必要です',
    notifyTitle: (state: string): string => `バックグラウンドのジョブ：${ended(state)}`,
    noWork: 'まだ手順はありません。ジョブはツールを使っていません。',
    loadFailed: (message: string): string => `ジョブの内容を読み込めませんでした：${message}`,
    agents: (n: number): string => `エージェント ${n} 体`,
    mapTitle: 'エージェントの地図',
    mapOpen: (n: number): string => `エージェントの地図：このチャットで ${n} 体が作業中`,
    main: 'このチャット',
    mainWorking: '作業中',
    mainIdle: 'あなたを待っています',
    queued: '順番待ち',
    stateWorking: '作業中',
    last: '前の手順',
    openAgent: (label: string): string => `${label} を開く`,
    back: '戻る',
    stopAgent: '停止',
  },
} as const;
