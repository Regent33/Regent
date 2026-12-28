export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+clic para abrir' : 'Ctrl+clic para abrir'),
    besideHint: (mac: boolean): string =>
      mac ? 'Option+clic para abrir junto al chat' : 'Alt+clic para abrir junto al chat',
    revealHint: (mac: boolean): string =>
      mac ? 'Cmd+clic para ver en su carpeta' : 'Ctrl+clic para ver en su carpeta',
  },
} as const;
