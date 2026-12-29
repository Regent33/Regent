import { library } from './library';

const num = (n: number) => n.toLocaleString('ja');

export const graph = {
  graph: {
    title: 'ナレッジグラフ',
    open: 'ナレッジグラフを開く',
    close: 'ナレッジグラフを閉じる',
    views: { label: '表示するもの', memory: '記憶', timeline: 'タイムライン', library: 'ライブラリ' },
    timeline: {
      label: 'Regent が覚えたこと（日ごと）',
      count: (things: number) => `${num(things)} 件覚えました`,
      today: '今日',
      yesterday: '昨日',
    },
    memory: {
      count: (memories: number, links: number) => `記憶 ${num(memories)} 件、リンク ${num(links)} 件`,
      empty: '記憶はまだありません',
      emptyHint: '覚えておいてほしいことを Regent に伝えてください。関連するものとつながって、ここに現れます。',
      error: 'ナレッジグラフを読み込めませんでした',
      canvasLabel: (memories: number) =>
        `記憶 ${num(memories)} 件の地図。矢印キーで移動、プラスとマイナスで拡大縮小、0 で全体を表示します。記憶を開くには検索を使ってください。`,
      search: { label: '記憶を検索', none: '一致する記憶はありません' },
      panel: { label: '記憶の詳細', noLinks: 'まだ何ともつながっていません' },
    },
    library,
    emptyAction: 'チャットを始める',
    retry: 'もう一度',
    zoomIn: '拡大',
    zoomOut: '縮小',
    fit: '全体を表示',
    kindsLabel: '記憶の種類',
    you: 'あなた',
    onlyKind: (kind: string) => `これだけ表示：${kind}`,
    kinds: {
      memory: '記憶',
      user: 'あなたのこと',
      episode: '会話',
      entity: '人や物',
      fact: '事実',
      goal: '目標',
      preference: '好み',
      habit: '習慣',
      constraint: '制約',
      page: 'ページ',
      skill: 'スキル',
    } as Record<string, string>,
    search: {
      results: '検索結果',
      found: (n: number, shown: number) => (n > shown ? `${num(n)} 件中、最初の ${shown} 件` : `${num(n)} 件`),
    },
    panel: {
      close: '閉じる',
      noContent: '詳細なし',
      changeAbout: 'エージェントのページで変更',
      relations: {
        similar_to: '似た記憶',
        from_session: '同じ会話から',
        see_also: 'つながるページ',
        about_you: 'あなたについて',
      } as Record<string, string>,
    },
  },
} as const;
