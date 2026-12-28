const num = (n: number) => n.toLocaleString('ja');
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} バイト` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${num(pages)} ページ、リンク ${num(links)} 件、出典 ${num(sources)} 件`,
    empty: 'ライブラリは空です',
    emptyHint: 'ファイルやウェブページを追加してください。Regent がつながったページを書き、各行の出典を示します。',
    error: 'ライブラリを読み込めませんでした',
    canvasLabel: (pages: number) =>
      `${num(pages)} ページの地図。矢印キーで移動、プラスとマイナスで拡大縮小、0 で全体を表示します。ページを開くには検索を使ってください。`,
    search: { label: 'ライブラリを検索', none: '一致するページはありません' },
    panel: { label: 'ページの詳細', noLinks: 'まだほかのページとつながっていません' },
  },
  openFolder: 'フォルダーを開く',
  yours: 'あなたが書いたもの',
  add: {
    open: 'ファイルやリンクを追加',
    title: 'ライブラリに追加',
    label: 'ファイルのパス、またはウェブアドレス',
    placeholder: 'パスやウェブアドレスを貼り付け',
    next: '続ける',
    choose: 'ファイルを選ぶ…',
    fileTypes: '文書',
    drop: 'このページにファイルをドロップしても追加できます。',
    dropping: 'ドロップしてライブラリに追加',
    one: '1 つずつお願いします。これが終わったら次のファイルをドロップしてください。',
    checking: (name: string) => `このパソコンで ${name} を読んでいます…`,
    price: (name: string, bytes: number) => `${name}、${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} が約 ${num(reads)} トークンを読み、最大 ${num(writes)} トークンを書きます。まだ何も送っていません。`,
    yes: '追加する',
    cancel: 'キャンセル',
    adding: (name: string) => `${name} についてのページを書いています。数分かかることがあります。`,
    already: (name: string) => `${name} はすでにライブラリにあります。`,
    added: (name: string, pages: number) => `${name} を追加しました：${num(pages)} ページ。`,
  },
  check: {
    open: '点検',
    title: 'ページの点検',
    checking: 'ページを見ています…',
    none: '切れたリンク、失われた出典、どこからもつながらないページはありません。',
    found: (n: number) => `確認したいこと ${num(n)} 件`,
    deep: '矛盾を探す',
    yes: 'ページを比べる',
    comparing: 'ページを比べています。数分かかることがあります。結果を見るには、このままお待ちください。',
    noConflicts: 'モデルは矛盾を見つけませんでした。',
  },
} as const;
