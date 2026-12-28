// Chat path links (shared/ui/PathText.tsx).
export const fileLinks = {
  fileLinks: {
    openHint: (mac: boolean): string => (mac ? 'Cmd+click to open' : 'Ctrl+click to open'),
    besideHint: (mac: boolean): string =>
      mac ? 'Option+click to open beside the chat' : 'Alt+click to open beside the chat',
    /** Programs, scripts, folders and Regent's own settings never open. */
    revealHint: (mac: boolean): string =>
      mac ? 'Cmd+click to show in its folder' : 'Ctrl+click to show in its folder',
  },
} as const;
