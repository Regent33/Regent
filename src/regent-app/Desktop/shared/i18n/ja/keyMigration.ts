export const keyMigration = {
  title: '自分のキーがないプロバイダーがあります',
  hint: 'それぞれにキーが入るまで、呼び出しは失敗します。クリックするまで何も移動しません。',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `「移動」を押すと、${name ?? 'プロバイダー'} がそのキーを使うようになります。` : '';
    return name === undefined
      ? `${to} にキーがないため、呼び出しは失敗します。そのキーが ${from} にあれば移動し、なければ追加してください。${then}`
      : `${name} には自分のキーがありません。${from} に ${name} のキーがあれば移動し、なければ ${name} のキーを追加してください。${then}`;
  },
  move: '移動',
  moveNamed: (from: string, to: string, name?: string): string =>
    `${name === undefined ? '' : `${name} 用に `}${from} を ${to} へ移動`,
} as const;
