import { library } from './library';

const num = (n: number) => n.toLocaleString('zh-Hant');

export const graph = {
  graph: {
    title: '知識圖譜',
    open: '開啟知識圖譜',
    close: '關閉知識圖譜',
    views: { label: '顯示內容', memory: '記憶', timeline: '時間軸', library: '資料庫' },
    timeline: {
      label: 'Regent 每天學到的事',
      count: (things: number) => `學到 ${num(things)} 件事`,
      today: '今天',
      yesterday: '昨天',
    },
    memory: {
      count: (memories: number, links: number) => `${num(memories)} 則記憶，${num(links)} 個連結`,
      empty: '還沒有記憶',
      emptyHint: '告訴 Regent 一件值得記住的事。它會出現在這裡，並和相關的內容連在一起。',
      error: '無法載入知識圖譜',
      canvasLabel: (memories: number) =>
        `${num(memories)} 則記憶的圖。方向鍵移動，加號和減號縮放，按 0 顯示全部。用搜尋開啟某則記憶。`,
      search: { label: '搜尋記憶', none: '沒有符合的記憶' },
      panel: { label: '記憶詳情', noLinks: '還沒有連到其他內容' },
    },
    library,
    emptyAction: '開始對話',
    retry: '再試一次',
    zoomIn: '放大',
    zoomOut: '縮小',
    fit: '顯示全部',
    kindsLabel: '記憶類型',
    you: '你',
    onlyKind: (kind: string) => `只顯示：${kind}`,
    kinds: {
      memory: '記憶',
      user: '關於你',
      episode: '對話',
      entity: '人或事物',
      fact: '事實',
      goal: '目標',
      preference: '偏好',
      habit: '習慣',
      constraint: '限制',
      page: '頁面',
      skill: '技能',
    } as Record<string, string>,
    search: {
      results: '搜尋結果',
      found: (n: number, shown: number) =>
        n > shown ? `共 ${num(n)} 個符合，顯示前 ${shown} 個` : `${num(n)} 個符合`,
    },
    panel: {
      close: '關閉',
      noContent: '沒有詳情',
      changeAbout: '在代理頁面修改',
      relations: {
        similar_to: '相似的記憶',
        from_session: '來自同一次對話',
        see_also: '連結的頁面',
        about_you: '關於你',
      } as Record<string, string>,
    },
  },
} as const;
