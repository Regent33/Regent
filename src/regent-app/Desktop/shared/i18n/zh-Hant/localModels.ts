export const localModels = {
  title: '本機模型',
  hint: '你在這台電腦上執行的伺服器。不需要金鑰：Regent 直接和它們溝通。',
  noKey: '不需要金鑰',
  baseUrlLabel: '基礎 URL',
  save: '儲存',
  add: '加入',
  added: '已加入',
  refresh: '重新檢查',
  steps: [
    '下載 Ollama 並開啟它。它是免費的。',
    '在它的視窗裡選一個模型，傳一則訊息，模型就會自動下載。',
    '回到這裡，按「重新檢查」，再按「加入」。',
  ],
  getOllama: '下載 Ollama',
  others: '其他伺服器',
  badAddress: '這個位址不對。正確的樣子: http://localhost:11434',
  checking: '檢查中…',
  addOption: (label: string): string => `${label} · 加入`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} 沒有在 ${url} 執行。用 \`${start}\` 啟動它。`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} 正在執行，但沒有回報任何模型。請載入一個，再重新檢查。`
      : `${name} 正在執行，但還沒有模型。取得一個：\`${load}\`。`,
  models: (n: number): string => `${n} 個模型`,
  keys: {
    looksLike: (shape: string): string => `看起來像 ${shape}`,
    getKey: '取得金鑰',
    noPrefix: '沒有固定開頭',
    local: '只有替自己的伺服器設了金鑰時才需要。大多數不需要。',
    notes: {
      OLLAMA_API_KEY: '只用於 Ollama 的雲端服務 (ollama.com)。這台電腦上的本機 Ollama 不需要金鑰。',
      HIGGSFIELD_API_KEY: '兩個部分，中間用冒號隔開：先是金鑰 ID，然後是隨它提供的密鑰。',
    } as Record<string, string>,
  },
} as const;
