export const generation = {
  title: '圖片、影片、聲音',
  description:
    '由誰來製作圖片、AI 影片短片、音樂和音效。你自己電腦上的免費，而且離線也能用。線上的要花錢，所以 Regent 會先顯示價格並詢問，自動模式下也一樣。用 Regent Create 製作的影片不花錢，也不需要這裡的任何設定。',
  image: '圖片',
  video: 'AI 影片短片',
  audio: '音樂和音效',
  provider: '供應商',
  providers: {
    '': '每次都問我',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'ChatGPT 方案（透過 Codex）',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI（免費，在你的電腦上）',
    webui: 'Stable Diffusion WebUI（免費，在你的電腦上）',
    localai: 'LocalAI（免費，在你的電腦上）',
    custom: '我自己的位址',
  },
  planHint:
    '由這台電腦上 OpenAI 自己的 Codex 程式製作，使用你的 ChatGPT 帳號登入。圖片會用掉方案裡的部分 Codex 額度，不另外收費。任何 ChatGPT 方案都不能製作影片。',
  model: '模型',
  modelHint: '供應商模型清單裡的正確名稱。',
  modelPlaceholder: '廠商/模型',
  running: '正在 {address} 執行。',
  notRunning: '沒有在執行。',
  example: '例如 {name}',
  checkAgain: '重新檢查',
  own: {
    comfyui: {
      model: '工作流程',
      modelHint:
        '在 ComfyUI 選擇 Export (API)，在文字的位置寫 {{prompt}}（歌詞寫 {{lyrics}}），然後存成 .json 檔，放進 Regent 自己的資料夾 (.regent) 裡的 workflows 資料夾。在這裡輸入檔名，不含 .json。',
      addressHint: '如果 ComfyUI 在這台電腦上以平常的位址執行，就留空。',
    },
    webui: {
      model: 'Checkpoint',
      modelHint: 'WebUI 視窗裡顯示的名稱。Forge 和 SD.Next 也可以。',
      addressHint: '啟動 WebUI 時加上 --api。如果它在這台電腦上以平常的位址執行，就留空。',
    },
    localai: {
      model: '模型',
      modelHint: '你為此在 LocalAI 中安裝的模型名稱。',
      addressHint: '如果 LocalAI 在這台電腦上以平常的位址執行，就留空。',
    },
  },
  address: '位址',
  addressHint: '能接受 OpenAI 圖片請求的伺服器。如果需要金鑰，請存在「API 金鑰」的「圖片生成供應商」下面。',
  keysTitle: '金鑰',
  apply: '套用',
} as const;
