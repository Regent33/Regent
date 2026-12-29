// Settings, About: the version, and the report file for a bug report.
export const about = {
  name: 'Regent',
  version: 'Version',
  privacy: 'Your keys, chats and memory stay on this computer. With an online model, what you ask goes to its provider so it can answer. With a model on this computer it goes nowhere. Regent sends no usage data.',
  licence: 'Free and open source, MIT licence.',
  source: 'Source code',
  issue: 'Issues on GitHub',
  news: 'What’s new',
  report: {
    title: 'Report a problem',
    hint: 'Saves a text file you can attach to a bug report. Regent sends nothing.',
    inside: 'In the file',
    insideItems: [
      'Regent’s version and this computer’s system',
      'Your settings, with secret values hidden',
      'Regent’s last three daily logs',
    ],
    outside: 'Left out',
    outsideItems: ['Your keys', 'Your chats and memory'],
    note: 'The logs can name your files, folders and websites. Read the file before you share it.',
    save: 'Save report',
    saving: 'Saving…',
    saved: 'Report saved',
    show: 'Show in folder',
  },
} as const;
