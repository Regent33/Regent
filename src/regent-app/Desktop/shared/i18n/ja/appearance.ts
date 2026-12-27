export const appearance = {
  title: '外観',
  description: 'このデバイスでの Regent の見た目です。',
  language: { label: '言語', hint: 'アプリの表示言語です。Regent 本人はあなたの言葉で答えます。', system: 'パソコンに合わせる' },
  themeLabel: 'テーマ',
  themes: { light: 'ライト', dark: 'ダーク', system: 'パソコンに合わせる' },
  call: {
    label: 'Butler との通話中',
    hint: '二人で話している間に表示されるものです。',
    options: { face: 'ドットの Regent', voice: '声' },
  },
  who: {
    label: 'Butler のキャラクター',
    hint: '顔と声はいっしょに変わります。',
    options: { him: '彼', her: '彼女' },
  },
  glass: { label: 'すりガラス', hint: 'デスクトップが横のパネル越しにやわらかく透けます。' },
  picture: {
    label: 'Regent の画像',
    hint: '左上の名前の横に表示されます。',
    options: { glasses: 'めがね', icon: 'アプリアイコン' },
  },
  foldOnCalls: {
    label: '通話中は左のパネルを隠す',
    hint: 'Butler がウィンドウ全体を使います。左上のボタンでパネルが戻ります。',
  },
  newChats: {
    label: '新規チャットにドットの Regent',
    hint: 'ページの下の端から顔を出します。',
  },
  dots: {
    label: 'ドット',
    hint: 'にぎやかなドットはポインターについてきて、Regent の作業中は波打ちます。オフにするとドットの Regent も隠れます。',
    options: { lively: 'にぎやか', still: '静か', off: 'オフ' },
  },
} as const;
