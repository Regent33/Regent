const num = (n: number) => n.toLocaleString('zh-Hant');
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} 位元組` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${num(pages)} 個頁面，${num(links)} 個連結，來自 ${num(sources)} 個來源`,
    empty: '資料庫是空的',
    emptyHint: '加入一個檔案或網頁。Regent 會寫出互相連結的頁面，並註明每一行的來源。',
    error: '無法載入資料庫',
    canvasLabel: (pages: number) =>
      `${num(pages)} 個頁面的圖。方向鍵移動，加號和減號縮放，按 0 顯示全部。用搜尋開啟某個頁面。`,
    search: { label: '搜尋資料庫', none: '沒有符合的頁面' },
    panel: { label: '頁面詳情', noLinks: '還沒有連到其他頁面' },
  },
  openFolder: '開啟資料夾',
  yours: '你寫的',
  add: {
    open: '加入檔案或連結',
    title: '加入資料庫',
    label: '檔案路徑或網址',
    placeholder: '貼上路徑或網址',
    next: '繼續',
    choose: '選擇檔案…',
    fileTypes: '文件',
    drop: '也可以把檔案拖到這個頁面。',
    dropping: '放開即可加入資料庫',
    one: '請一次一個：這個加好後再拖下一個。',
    checking: (name: string) => `正在這台電腦上讀取 ${name}…`,
    price: (name: string, bytes: number) => `${name}，${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} 大約讀取 ${num(reads)} 個 token，最多寫入 ${num(writes)} 個。目前還沒有傳送任何內容給它。`,
    yes: '加入',
    cancel: '取消',
    adding: (name: string) => `正在寫關於 ${name} 的頁面。可能需要幾分鐘。`,
    already: (name: string) => `${name} 已經在資料庫裡。`,
    added: (name: string, pages: number) => `已加入 ${name}：${num(pages)} 個頁面。`,
  },
  check: {
    open: '檢查',
    title: '頁面檢查',
    checking: '正在查看頁面…',
    none: '沒有失效的連結、遺失的來源，也沒有無人連結的頁面。',
    found: (n: number) => `${num(n)} 處值得看一下`,
    deep: '找出矛盾',
    yes: '比較頁面',
    comparing: '正在比較頁面。可能需要幾分鐘。請留在這裡看結果。',
    noConflicts: '模型沒有發現矛盾。',
  },
} as const;
