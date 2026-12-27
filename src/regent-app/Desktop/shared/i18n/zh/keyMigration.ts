export const keyMigration = {
  title: '有些提供商没有自己的密钥',
  hint: '没有密钥，它们的调用就会失败。你点击之前，什么都不会移动。',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `，然后点“移动”，让${name === undefined ? '提供商' : ` ${name} `}使用它` : '';
    return name === undefined
      ? `${to} 里没有密钥，所以这些调用会失败。如果密钥在 ${from} 里，就移动它；如果没有，就添加一个${then}。`
      : `${name} 没有自己的密钥。如果 ${from} 里是你的 ${name} 密钥，就移动它；如果不是，就添加一个 ${name} 密钥${then}。`;
  },
  move: '移动',
  moveNamed: (from: string, to: string, name?: string): string =>
    `把 ${from} 移动到 ${to}${name === undefined ? '' : `，供 ${name} 使用`}`,
} as const;
