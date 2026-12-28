export const keyMigration = {
  title: 'Einige Anbieter haben keinen eigenen Schlüssel',
  hint: 'Ihre Aufrufe scheitern, bis jeder einen Schlüssel hat. Nichts wird verschoben, bis du klickst.',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? ` und drücke dann Verschieben, damit ${name ?? 'der Anbieter'} ihn nutzt` : '';
    return name === undefined
      ? `In ${to} steht kein Schlüssel, deshalb scheitern diese Aufrufe. Wenn ${from} ihn enthält, verschiebe ihn; sonst trage einen ein${then}.`
      : `${name} hat keinen eigenen Schlüssel. Wenn ${from} deinen Schlüssel für ${name} enthält, verschiebe ihn; sonst trage einen für ${name} ein${then}.`;
  },
  move: 'Verschieben',
  moveNamed: (from: string, to: string, name?: string): string =>
    `${from} nach ${to} verschieben${name === undefined ? '' : ` für ${name}`}`,
} as const;
