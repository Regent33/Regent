export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+クリックで開く' : 'Ctrl+クリックで開く'),
    besideHint: (mac: boolean): string => (mac ? 'Option+クリックでチャットの横に開く' : 'Alt+クリックでチャットの横に開く'),
    revealHint: (mac: boolean): string => (mac ? 'Cmd+クリックでフォルダーに表示' : 'Ctrl+クリックでフォルダーに表示'),
  },
} as const;
