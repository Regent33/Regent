export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+click para buksan' : 'Ctrl+click para buksan'),
    besideHint: (mac: boolean): string =>
      mac ? 'Option+click para buksan sa tabi ng chat' : 'Alt+click para buksan sa tabi ng chat',
    revealHint: (mac: boolean): string =>
      mac ? 'Cmd+click para ipakita sa folder nito' : 'Ctrl+click para ipakita sa folder nito',
  },
} as const;
