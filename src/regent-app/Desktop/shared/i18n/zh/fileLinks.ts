export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+点击打开' : 'Ctrl+点击打开'),
    besideHint: (mac: boolean): string => (mac ? 'Option+点击在对话旁打开' : 'Alt+点击在对话旁打开'),
    revealHint: (mac: boolean): string => (mac ? 'Cmd+点击在文件夹中显示' : 'Ctrl+点击在文件夹中显示'),
  },
} as const;
