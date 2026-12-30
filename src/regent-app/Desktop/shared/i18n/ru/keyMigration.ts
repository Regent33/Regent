export const keyMigration = {
  title: 'У некоторых провайдеров нет своего ключа',
  hint: 'Их запросы не работают, пока у каждого нет ключа. Ничего не переместится, пока вы не нажмёте.',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `, затем нажмите «Переместить», чтобы ${name ?? 'провайдер'} его использовал` : '';
    return name === undefined
      ? `В ${to} нет ключа, поэтому эти запросы не работают. Если он лежит в ${from}, переместите его; если нет, добавьте новый${then}.`
      : `У ${name} нет своего ключа. Если ваш ключ ${name} лежит в ${from}, переместите его; если нет, добавьте ключ ${name}${then}.`;
  },
  move: 'Переместить',
  moveNamed: (from: string, to: string, name?: string): string =>
    `Переместить ${from} в ${to}${name === undefined ? '' : ` для ${name}`}`,
} as const;
