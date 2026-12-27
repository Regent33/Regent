export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: 'お仕えするために。',
    starters: [
      { label: '1 週間の計画', text: 'カレンダーを見て今週の計画を立てて' },
      { label: 'メモを PDF に', text: 'このメモを 1 ページの PDF にして' },
      { label: 'ページを見張る', text: 'このウェブページが変わったら教えて：' },
    ],
  },
  needsModel: {
    text: 'Regent が答えるにはモデルが必要です。提供元のモデルか、このコンピューターで動くモデルを使ってください。',
    key: 'キーを追加',
    local: 'このコンピューターを使う',
    choose: 'モデルを選ぶ',
  },
  ui: {
    loading: '作業中',
    errorTitle: '問題が起きました',
    comingSoon: 'このページは予定にありますが、まだできていません。',
  },
  pages: {
    skills: 'スキル、ツール、コネクター',
    settings: '設定',
  },
  splash: {
    connecting: '接続中',
  },
  media: {
    openSettings: 'Windows の設定を開く',
    tryAgain: 'もう一度',
    unnamed: {
      microphone: (n: number): string => `マイク ${n}`,
      camera: (n: number): string => `カメラ ${n}`,
    },
    microphone: {
      blocked: 'Windows がマイクをブロックしています。マイクへのアクセスと「デスクトップ アプリにマイクへのアクセスを許可する」をオンにして、もう一度お試しください。',
      missing: 'マイクが見つかりません。接続するか、「設定 → 声」で別のマイクを選んでください。',
      busy: 'ほかのアプリがマイクを使っています。閉じてから、もう一度お試しください。',
      other: 'マイクを開始できませんでした。もう一度試すか、「設定 → 声」で別のマイクを選んでください。',
      silent: '「{device}」から音が届いていません。「設定 → 声」でマイクを選ぶか、Windows の既定の録音デバイスにしてください。',
    },
    camera: {
      blocked: 'Windows がカメラをブロックしています。カメラへのアクセスと「デスクトップ アプリにカメラへのアクセスを許可する」をオンにして、もう一度お試しください。',
      missing: 'カメラが見つかりません。接続するか、「設定 → 声」で別のカメラを選んでください。',
      busy: 'ほかのアプリがカメラを使っています。閉じてから、もう一度お試しください。',
      other: 'カメラを開始できませんでした。もう一度試すか、「設定 → 声」で別のカメラを選んでください。',
    },
  },
  contextMenu: {
    cut: '切り取り',
    copy: 'コピー',
    paste: '貼り付け',
    selectAll: 'すべて選択',
  },
} as const;
