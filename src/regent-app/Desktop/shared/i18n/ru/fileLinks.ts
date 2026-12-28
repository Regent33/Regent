export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+щелчок: открыть' : 'Ctrl+щелчок: открыть'),
    besideHint: (mac: boolean): string =>
      mac ? 'Option+щелчок: открыть рядом с чатом' : 'Alt+щелчок: открыть рядом с чатом',
    revealHint: (mac: boolean): string =>
      mac ? 'Cmd+щелчок: показать в папке' : 'Ctrl+щелчок: показать в папке',
  },
} as const;
