export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+Klick zum Öffnen' : 'Ctrl+Klick zum Öffnen'),
    besideHint: (mac: boolean): string =>
      mac ? 'Option+Klick öffnet neben dem Chat' : 'Alt+Klick öffnet neben dem Chat',
    revealHint: (mac: boolean): string =>
      mac ? 'Cmd+Klick zeigt es im Ordner' : 'Ctrl+Klick zeigt es im Ordner',
  },
} as const;
