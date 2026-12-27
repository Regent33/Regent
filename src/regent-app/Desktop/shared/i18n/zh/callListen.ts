export const callListen = {
  title: '语音转文字',
  hint: 'Butler 和随处 Regent (Ctrl + Alt) 怎样听你说话。在这台电脑上识别是免费的，你的声音也留在这里。在线服务使用你自己的密钥。',
  providerLabel: '识别服务',
  whisperNote: '使用下面的 Whisper 大小和语言。',
  localLabel: '识别引擎',
  localHint:
    '“自动”用 Parakeet 听英语，更快，错误也更少。空间足够时会下载一次（约 500 MB），下载期间由 Whisper 继续听。其他语言始终使用 Whisper。',
  localAuto: '自动',
  localWhisper: '仅 Whisper',
  privacy: '你在通话中说的话会发送给 {provider} 转成文字。',
  modelLabel: '模型',
  testLabel: '测试',
  testHint: '向 {provider} 发送半秒静音来检查密钥，并告诉你用了多久。',
  testButton: '测试',
  fallback: '如果 {provider} 出错，就由你有密钥的另一个语音转文字服务来听这一轮，最后才用这台电脑。',
} as const;
