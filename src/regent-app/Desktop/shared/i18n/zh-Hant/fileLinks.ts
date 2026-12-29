export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+點按以開啟' : 'Ctrl+點按以開啟'),
    besideHint: (mac: boolean): string => (mac ? 'Option+點按在對話旁開啟' : 'Alt+點按在對話旁開啟'),
    revealHint: (mac: boolean): string => (mac ? 'Cmd+點按在資料夾中顯示' : 'Ctrl+點按在資料夾中顯示'),
  },
} as const;
