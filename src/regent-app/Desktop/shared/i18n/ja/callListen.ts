export const callListen = {
  title: '音声認識',
  hint: 'Butler とどこでも Regent (Ctrl + Alt) があなたの声を聞く方法です。このパソコンでの認識は無料で、声は外に出ません。オンラインのサービスは自分のキーを使います。',
  providerLabel: '聞き取り',
  whisperNote: '下の Whisper のサイズと言語を使います。',
  localLabel: '認識エンジン',
  localHint:
    '自動では、英語をより速く正確な Parakeet が聞き取ります。空きがあれば一度だけダウンロードし（約 500 MB）、その間は Whisper が聞きます。ほかの言語はいつも Whisper です。',
  localAuto: '自動',
  localWhisper: 'Whisper のみ',
  privacy: '通話で話した内容は、文字にするため {provider} に送られます。',
  modelLabel: 'モデル',
  testLabel: 'テスト',
  testHint: '0.5 秒の無音を {provider} に送ってキーを確認し、かかった時間をお知らせします。',
  testButton: 'テスト',
  fallback: '{provider} が失敗したら、キーのある別の音声認識がそのターンを聞き取り、最後はこのパソコンが担当します。',
} as const;
