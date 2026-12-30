export const keyMigration = {
  title: 'Algunos proveedores no tienen clave propia',
  hint: 'Sus llamadas fallan hasta que cada uno tenga su clave. No se mueve nada hasta que hagas clic.',
  consequence: (name: string | undefined, from: string, to: string, rebind = false): string => {
    const then = rebind ? ` y pulsa Mover para que ${name ?? 'el proveedor'} la use` : '';
    return name === undefined
      ? `No hay clave en ${to}, así que esas llamadas fallan. Si ${from} tiene esa clave, muévela; si no, añade una${then}.`
      : `${name} no tiene clave propia. Si ${from} tiene tu clave de ${name}, muévela; si no, añade una clave de ${name}${then}.`;
  },
  move: 'Mover',
  moveNamed: (from: string, to: string, name?: string): string =>
    `Mover ${from} a ${to}${name === undefined ? '' : ` para ${name}`}`,
} as const;
