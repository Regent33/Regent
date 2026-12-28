// The status bar's update notice and its card. Every problem the shell can
// report (src-tauri/src/update) has its own words in `problems`.
export const appUpdate = {
  appUpdate: {
    label: 'Update',
    labelDownloading: (percent: number): string => `Downloading ${percent}%`,
    labelReady: 'Update ready',
    title: (version: string): string => `Regent ${version} is out`,
    /** The notice's tooltip. */
    hint: (version: string, have: string): string => `Regent ${version} is out. You have ${have}.`,
    have: 'You have',
    latest: 'New version',
    about: 'Regent downloads Setup from its own GitHub page and checks it. Nothing opens until you say so.',
    whatsNew: "What's new",
    download: 'Download and install',
    downloading: 'Downloading Setup',
    cancel: 'Cancel',
    ready: (version: string): string => `Regent ${version} is downloaded and checked`,
    next: 'Regent closes and Setup opens. Your chats, keys and settings stay.',
    terminal: 'If Regent also runs in a terminal, close it there first.',
    later: 'Not now',
    open: 'Close Regent and open Setup',
    opening: 'Opening Setup…',
    failed: "The update didn't work",
    releasePage: 'Open the release page',
    retry: 'Try again',
    problems: {
      noSetup:
        "This release has no Setup for this computer yet, or no checksum for it. Regent doesn't install a file it can't check.",
      noCurl: 'Regent uses the program curl to download, and this computer has none. Get Setup from the release page.',
      network: 'The download stopped, or GitHub could not be reached. Check your connection and try again.',
      redirect: "The download was sent on to a server that isn't GitHub's, so Regent stopped it.",
      mismatch: 'The file is not the one Regent published, so it was deleted. Nothing was opened.',
      disk: "Setup couldn't be saved. Check that the disk has room and that Setup isn't already open.",
      open: "Setup didn't open. Regent is still running and nothing was changed.",
    },
  },
};
