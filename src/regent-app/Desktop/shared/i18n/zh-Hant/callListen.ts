export const callListen = {
  title: '語音轉文字',
  hint: 'Butler 和隨處 Regent (Ctrl + Alt) 怎麼聽你說話。在這台電腦上辨識是免費的，你的聲音也留在這裡。線上服務使用你自己的金鑰。',
  providerLabel: '辨識服務',
  whisperNote: '使用下面的 Whisper 大小和語言。',
  localLabel: '辨識引擎',
  localHint:
    '「自動」用 Parakeet 聽英語，速度更快，錯誤也更少。空間足夠時會下載一次（約 500 MB），下載期間由 Whisper 繼續聽。其他語言一律使用 Whisper。',
  localAuto: '自動',
  localWhisper: '只用 Whisper',
  privacy: '你在通話中說的話會傳送給 {provider} 轉成文字。',
  modelLabel: '模型',
  testLabel: '測試',
  testHint: '傳送半秒的靜音給 {provider} 來檢查金鑰，並告訴你花了多久。',
  testButton: '測試',
  fallback: '如果 {provider} 失敗，就由你有金鑰的另一個語音轉文字服務來聽這一回合，最後才用這台電腦。',
} as const;
