export const localModels = {
  title: '本地模型',
  hint: '你在这台电脑上运行的服务器。不需要密钥：Regent 直接和它们通信。',
  noKey: '不需要密钥',
  baseUrlLabel: '基础 URL',
  save: '保存',
  add: '添加',
  added: '已添加',
  refresh: '重新检查',
  steps: [
    '下载 Ollama 并打开它。它是免费的。',
    '在它的窗口里选一个模型，发一条消息，模型就会自动下载。',
    '回到这里，点“重新检查”，再点“添加”。',
  ],
  getOllama: '下载 Ollama',
  others: '其他服务器',
  badAddress: '这个地址不对。正确的样子: http://localhost:11434',
  checking: '正在检查…',
  addOption: (label: string): string => `${label} · 添加`,
  notRunning: (name: string, url: string, start: string): string =>
    `${name} 没有在 ${url} 运行。用 \`${start}\` 启动它。`,
  noModels: (name: string, load: string | undefined): string =>
    load === undefined
      ? `${name} 正在运行，但没有报告任何模型。请加载一个，再重新检查。`
      : `${name} 正在运行，但还没有模型。获取一个：\`${load}\`。`,
  models: (n: number): string => `${n} 个模型`,
  keys: {
    looksLike: (shape: string): string => `形如 ${shape}`,
    getKey: '获取密钥',
    noPrefix: '没有固定前缀',
    local: '只有给自己的服务器设了密钥时才需要。大多数不需要。',
    notes: {
      OLLAMA_API_KEY: '仅用于 Ollama 的云服务 (ollama.com)。这台电脑上的本地 Ollama 不需要密钥。',
      HIGGSFIELD_API_KEY: '两部分，中间用冒号隔开：先是密钥 ID，然后是随它提供的私钥。',
    } as Record<string, string>,
  },
} as const;
