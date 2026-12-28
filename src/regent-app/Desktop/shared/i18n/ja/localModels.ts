export const localModels = {
  title: 'ローカルモデル',
  hint: 'このパソコンで動かすサーバーです。キーは不要で、Regent が直接やり取りします。',
  noKey: 'キー不要',
  baseUrlLabel: 'ベース URL',
  save: '保存',
  add: '追加',
  added: '追加済み',
  refresh: '再確認',
  steps: [
    'Ollama を入手して開きます。無料です。',
    'そのウィンドウでモデルを選び、一度メッセージを送ります。あとは自動でダウンロードされます。',
    'ここに戻って「再確認」を押し、次に「追加」を押します。',
  ],
  getOllama: 'Ollama を入手',
  others: 'ほかのサーバー',
  badAddress: 'このアドレスは正しくありません。正しい形の例: http://localhost:11434',
  checking: '確認中…',
  addOption: (label: string): string => `${label} · 追加`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} は ${url} で動いていません。\`${start}\` で起動してください。`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} は動いていますが、モデルが見つかりません。読み込んでから再確認してください。`
      : `${name} は動いていますが、モデルがまだありません。入手するには：\`${load}\``,
  models: (n: number): string => `モデル ${n} 個`,
  keys: {
    looksLike: (shape: string): string => `形式：${shape}`,
    getKey: 'キーを入手',
    noPrefix: '決まった先頭文字なし',
    local: '自分のサーバーにキーを設定した場合だけ必要です。ほとんどは不要です。',
    notes: {
      OLLAMA_API_KEY: 'Ollama のクラウドサービス (ollama.com) 専用です。このパソコンのローカル Ollama にキーは不要です。',
      HIGGSFIELD_API_KEY: 'コロンで区切った 2 つの部分です。先にキー ID、次に一緒に発行されたシークレット。',
    } as Record<string, string>,
  },
} as const;
