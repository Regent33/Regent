export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: '為你效勞。',
    starters: [
      { label: '安排我的一週', text: '依照我的行事曆安排這一週' },
      { label: '筆記變 PDF', text: '把這些筆記做成一頁 PDF' },
      { label: '盯著一個網頁', text: '這個網頁有變動時告訴我：' },
    ],
  },
  needsModel: {
    text: 'Regent 需要一個模型才能回答你。可以用服務商的模型，也可以用在這台電腦上執行的模型。',
    key: '新增金鑰',
    local: '使用這台電腦',
    choose: '選擇模型',
  },
  ui: {
    loading: '處理中',
    errorTitle: '出了點問題',
    stopped: '這個頁面停止運作了',
    stoppedAbout: 'Regent 的其他部分照常運作。原因在記錄裡。',
    loadAgain: '重新載入',
    comingSoon: '這個頁面在計畫中，還沒做好。',
  },
  pages: {
    skills: '技能、工具和連接器',
    settings: '設定',
  },
  splash: {
    connecting: '連線中',
  },
  media: {
    openSettings: '開啟 Windows 設定',
    tryAgain: '再試一次',
    unnamed: {
      microphone: (n: number): string => `麥克風 ${n}`,
      camera: (n: number): string => `相機 ${n}`,
    },
    microphone: {
      blocked: 'Windows 封鎖了麥克風。請開啟麥克風存取權和「允許傳統型應用程式存取您的麥克風」，然後再試一次。',
      missing: '找不到麥克風。請接上一個，或在「設定 → 語音」另選一個。',
      busy: '其他應用程式正在使用麥克風。請關閉它再試一次。',
      other: '麥克風無法啟動。請再試一次，或在「設定 → 語音」另選一個。',
      silent: '「{device}」沒有傳來聲音。請在「設定 → 語音」選擇你的麥克風，或把它設為 Windows 的預設錄音裝置。',
    },
    camera: {
      blocked: 'Windows 封鎖了相機。請開啟相機存取權和「允許傳統型應用程式存取您的相機」，然後再試一次。',
      missing: '找不到相機。請接上一台，或在「設定 → 語音」另選一台。',
      busy: '其他應用程式正在使用相機。請關閉它再試一次。',
      other: '相機無法啟動。請再試一次，或在「設定 → 語音」另選一台。',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: '選擇時間',
    pickDay: '選擇日期',
    hours: '小時',
    minutes: '分鐘',
    hour: (h: string): string => `${h} 點`,
    minute: (m: number): string => `${m} 分`,
    half: '上午或下午',
    earlier: '上個月',
    later: '下個月',
    today: '今天',
  },
  contextMenu: {
    cut: '剪下',
    copy: '複製',
    paste: '貼上',
    selectAll: '全選',
    failed: (action: string): string => `「${action}」失敗。請檢查選取範圍或使用快速鍵。`,
  },
} as const;
