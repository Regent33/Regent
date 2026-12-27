export const keyMigration = {
  title: 'Certains fournisseurs n’ont pas leur propre clé',
  hint: 'Leurs appels échouent tant qu’il leur manque une clé. Rien ne bouge avant votre clic.',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? `, puis cliquez sur Déplacer pour la donner à ${name ?? 'ce fournisseur'}` : '';
    return name === undefined
      ? `Aucune clé dans ${to}, donc ces appels échouent. Si ${from} contient cette clé, déplacez-la ; sinon, ajoutez-en une${then}.`
      : `${name} n’a pas sa propre clé. Si ${from} contient votre clé ${name}, déplacez-la ; sinon, ajoutez une clé ${name}${then}.`;
  },
  move: 'Déplacer',
  moveNamed: (from: string, to: string, name?: string): string =>
    `Déplacer ${from} vers ${to}${name === undefined ? '' : ` pour ${name}`}`,
} as const;
