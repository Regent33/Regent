export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: 'Built to serve.',
    starters: [
      { label: 'Plan my week', text: 'Plan my week from my calendar' },
      { label: 'Notes to a PDF', text: 'Turn these notes into a one-page PDF' },
      { label: 'Watch a web page', text: 'Tell me when this web page changes: ' },
    ],
  },
  needsModel: {
    text: 'Regent needs a model to answer you. Use one from a provider, or one that runs on this computer.',
    key: 'Add a key',
    local: 'Use this computer',
    choose: 'Choose a model',
  },
  ui: {
    loading: 'Working',
    errorTitle: 'Something went wrong',
    stopped: 'This page stopped working',
    stoppedAbout: 'The rest of Regent goes on. The reason is in the log.',
    loadAgain: 'Load again',
    comingSoon: 'This page is on the roadmap, not built yet.',
  },
  pages: {
    skills: 'Skills, tools and connectors',
    settings: 'Settings',
  },
  splash: {
    connecting: 'Connecting',
  },
  // Why the mic or camera would not start — one line each, with the fix.
  media: {
    openSettings: 'Open Windows settings',
    tryAgain: 'Try again',
    /** A device that gives no name of its own. */
    unnamed: {
      microphone: (n: number): string => `Microphone ${n}`,
      camera: (n: number): string => `Camera ${n}`,
    },
    microphone: {
      blocked:
        'Windows is blocking the microphone. Turn on microphone access and "Let desktop apps access your microphone", then try again.',
      missing: 'No microphone found. Plug one in, or pick another in Settings → Voice.',
      busy: 'Another app is using the microphone. Close it and try again.',
      other: 'The microphone could not start. Try again, or pick another in Settings → Voice.',
      silent:
        '"{device}" is sending no sound. Pick your microphone in Settings → Voice, or make it the Windows default recording device.',
    },
    camera: {
      blocked:
        'Windows is blocking the camera. Turn on camera access and "Let desktop apps access your camera", then try again.',
      missing: 'No camera found. Plug one in, or pick another in Settings → Voice.',
      busy: 'Another app is using the camera. Close it and try again.',
      other: 'The camera could not start. Try again, or pick another in Settings → Voice.',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: 'Pick a time',
    pickDay: 'Pick a day',
    hours: 'Hours',
    minutes: 'Minutes',
    hour: (h: string): string => `${h} o’clock`,
    minute: (m: number): string => `${m} minutes`,
    half: 'Half of the day',
    earlier: 'Earlier month',
    later: 'Next month',
    today: 'Today',
  },
  contextMenu: {
    cut: 'Cut',
    copy: 'Copy',
    paste: 'Paste',
    selectAll: 'Select all',
    failed: (action: string): string => `${action} didn’t work. Check the selection or use the keyboard shortcut.`,
  },
} as const;
