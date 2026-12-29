export const generation = {
  title: '画像、動画、音',
  description:
    '画像、AI 動画クリップ、音楽、効果音をだれが作るかを決めます。自分のパソコンで動くものは無料で、オフラインでも使えます。オンラインのものは有料なので、Regent は自動モードでも先に料金を見せて確認します。Regent Create で作る動画は無料で、ここの設定は不要です。',
  image: '画像',
  video: 'AI 動画クリップ',
  audio: '音楽と効果音',
  provider: 'プロバイダー',
  providers: {
    '': '毎回たずねる',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'ChatGPT プラン（Codex 経由）',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI（無料、自分のパソコン）',
    webui: 'Stable Diffusion WebUI（無料、自分のパソコン）',
    localai: 'LocalAI（無料、自分のパソコン）',
    custom: '自分のアドレス',
  },
  planHint:
    'このコンピューターにある OpenAI 自身の Codex が、あなたの ChatGPT アカウントで作ります。画像はプランの Codex の上限を少し使い、追加料金はかかりません。動画を作れる ChatGPT プランはありません。',
  model: 'モデル',
  modelHint: 'プロバイダーのモデル一覧にある正確な名前です。',
  modelPlaceholder: '提供元/モデル',
  running: '{address} で動いています。',
  notRunning: '動いていません。',
  example: '例：{name}',
  checkAgain: '再確認',
  own: {
    comfyui: {
      model: 'ワークフロー',
      modelHint:
        'ComfyUI で Export (API) を選び、文章が入る場所に {{prompt}}（歌詞なら {{lyrics}}）と書いて、Regent のフォルダー (.regent) の中の workflows フォルダーに .json ファイルとして保存します。ここには .json を除いたファイル名を入力してください。',
      addressHint: 'ComfyUI がこのパソコンのいつものアドレスで動いているなら、空欄のままにします。',
    },
    webui: {
      model: 'チェックポイント',
      modelHint: 'WebUI の画面に出ている名前です。Forge と SD.Next でも使えます。',
      addressHint: 'WebUI を --api つきで起動してください。このパソコンのいつものアドレスで動いているなら、空欄のままにします。',
    },
    localai: {
      model: 'モデル',
      modelHint: 'このために LocalAI に入れたモデルの名前です。',
      addressHint: 'LocalAI がこのパソコンのいつものアドレスで動いているなら、空欄のままにします。',
    },
  },
  address: 'アドレス',
  addressHint: 'OpenAI の画像リクエストを受け付けるサーバーです。キーが必要なら「API キー」の「画像生成プロバイダー」に保存してください。',
  keysTitle: 'キー',
  apply: '適用',
} as const;
