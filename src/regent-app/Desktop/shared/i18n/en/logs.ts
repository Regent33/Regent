// Settings, Logs.
export const logs = {
  title: 'Logs',
  description: 'What Regent wrote down about his own work. Keys and passwords are taken out.',
  search: 'Search the log',
  filter: 'Show',
  filters: { all: 'Everything', warn: 'Warnings and errors', error: 'Errors', safety: 'Permissions and changes' },
  which: 'Which log',
  names: { engine: 'Regent', voice: 'Voice', gateway: 'Messaging', cli: 'Terminal' },
  day: 'Day',
  newest: 'Newest',
  copy: 'Copy',
  copied: 'Copied',
  nothingFound: 'Nothing in this log matches',
  nothingYet: 'Nothing written down yet',
  more: 'Only the newest lines are shown. Search to find older ones.',
  levels: { info: 'Info', warn: 'Warning', error: 'Error' },
} as const;
