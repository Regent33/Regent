export const keyMigration = {
  title: 'May mga provider na walang sariling key',
  hint: 'Papalya ang mga tawag nila hangga’t walang key ang bawat isa. Walang lilipat hangga’t hindi ka nagki-click.',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `, tapos pindutin ang Ilipat para ituro roon ang ${name ?? 'provider'}` : '';
    return name === undefined
      ? `Walang key sa ${to}, kaya papalya ang mga tawag na iyon. Kung nasa ${from} ang key na iyon, ilipat ito; kung wala, magdagdag ng isa${then}.`
      : `Walang sariling key ang ${name}. Kung nasa ${from} ang ${name} key mo, ilipat ito; kung wala, magdagdag ng ${name} key${then}.`;
  },
  move: 'Ilipat',
  moveNamed: (from: string, to: string, name?: string): string =>
    `Ilipat ang ${from} sa ${to}${name === undefined ? '' : ` para sa ${name}`}`,
} as const;
