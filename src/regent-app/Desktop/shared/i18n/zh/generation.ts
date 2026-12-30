export const generation = {
  title: '图片、视频、声音',
  description:
    '由谁来制作图片、AI 视频短片、音乐和音效。你自己电脑上的免费，而且离线可用。在线的要花钱，所以 Regent 会先显示价格并询问，自动模式下也一样。用 Regent Create 制作的视频不花钱，也不需要这里的任何设置。',
  image: '图片',
  video: 'AI 视频短片',
  audio: '音乐和音效',
  provider: '提供商',
  providers: {
    '': '每次都问我',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'ChatGPT 套餐（通过 Codex）',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI（免费，在你的电脑上）',
    webui: 'Stable Diffusion WebUI（免费，在你的电脑上）',
    localai: 'LocalAI（免费，在你的电脑上）',
    custom: '我自己的地址',
  },
  planHint:
    '由这台电脑上 OpenAI 自己的 Codex 程序制作，使用你的 ChatGPT 账号登录。图片会占用套餐里的 Codex 额度，不另外收费。任何 ChatGPT 套餐都不能制作视频。',
  model: '模型',
  modelHint: '提供商模型列表里的准确名称。',
  modelPlaceholder: '厂商/模型',
  running: '正在 {address} 运行。',
  notRunning: '没有运行。',
  example: '例如 {name}',
  checkAgain: '重新检查',
  own: {
    comfyui: {
      model: '工作流',
      modelHint:
        '在 ComfyUI 中选择 Export (API)，在文字的位置写 {{prompt}}（歌词写 {{lyrics}}），然后存成 .json 文件，放进 Regent 自己的文件夹 (.regent) 里的 workflows 文件夹。在这里输入文件名，不带 .json。',
      addressHint: '如果 ComfyUI 在这台电脑上用默认地址运行，就留空。',
    },
    webui: {
      model: '检查点',
      modelHint: 'WebUI 窗口里显示的名称。Forge 和 SD.Next 也可以。',
      addressHint: '用 --api 启动 WebUI。如果它在这台电脑上用默认地址运行，就留空。',
    },
    localai: {
      model: '模型',
      modelHint: '你为此在 LocalAI 中安装的模型名称。',
      addressHint: '如果 LocalAI 在这台电脑上用默认地址运行，就留空。',
    },
  },
  address: '地址',
  addressHint: '能接受 OpenAI 图片请求的服务器。如果需要密钥，请保存在“API 密钥”的“图片生成提供商”下面。',
  keysTitle: '密钥',
  apply: '应用',
} as const;
