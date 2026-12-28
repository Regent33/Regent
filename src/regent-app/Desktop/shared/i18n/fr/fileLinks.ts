export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+clic pour ouvrir' : 'Ctrl+clic pour ouvrir'),
    besideHint: (mac: boolean): string =>
      mac ? 'Option+clic pour ouvrir à côté de la discussion' : 'Alt+clic pour ouvrir à côté de la discussion',
    revealHint: (mac: boolean): string =>
      mac ? 'Cmd+clic pour voir dans son dossier' : 'Ctrl+clic pour voir dans son dossier',
  },
} as const;
