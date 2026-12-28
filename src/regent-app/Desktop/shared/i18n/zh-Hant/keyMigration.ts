export const keyMigration = {
  title: '有些供應商沒有自己的金鑰',
  hint: '沒有金鑰，它們的呼叫就會失敗。你按下之前，什麼都不會移動。',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `，然後按「移動」，讓${name === undefined ? '供應商' : ` ${name} `}使用它` : '';
    return name === undefined
      ? `${to} 裡沒有金鑰，所以這些呼叫會失敗。如果金鑰在 ${from} 裡，就移動它；如果沒有，就加入一個${then}。`
      : `${name} 沒有自己的金鑰。如果 ${from} 裡是你的 ${name} 金鑰，就移動它；如果不是，就加入一個 ${name} 金鑰${then}。`;
  },
  move: '移動',
  moveNamed: (from: string, to: string, name?: string): string =>
    `把 ${from} 移到 ${to}${name === undefined ? '' : `，供 ${name} 使用`}`,
} as const;
