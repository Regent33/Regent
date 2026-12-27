/** Settings, Appearance. */
export const appearance = {
  title: 'Appearance',
  description: 'How Regent looks on this device.',
  language: { label: 'Language', hint: 'What the App is written in. Regent himself answers in yours.', system: 'Same as your computer' },
  themeLabel: 'Theme',
  themes: { light: 'Light', dark: 'Dark', system: 'Same as your computer' },
  call: {
    label: 'On a call with Butler',
    hint: 'What you see while the two of you talk.',
    options: { face: 'Dotted Regent', voice: 'Voice' },
  },
  who: {
    label: "Butler's character",
    hint: 'The face and the voice change together.',
    options: { him: 'Him', her: 'Her' },
  },
  glass: { label: 'Frosted glass', hint: 'Your desktop shines softly through the side panels.' },
  picture: {
    label: 'Regent’s picture',
    hint: 'Shown next to the name, at the top left.',
    options: { glasses: 'Glasses', icon: 'App icon' },
  },
  foldOnCalls: {
    label: 'Hide the left panel on calls',
    hint: 'Butler gets the whole window. The button at the top left brings the panel back.',
  },
  newChats: {
    label: 'Dotted Regent on new chats',
    hint: 'He looks over the lower edge of the page.',
  },
  dots: {
    label: 'Dots',
    hint: 'Lively dots follow your pointer and ripple while Regent works. Off hides dotted Regent too.',
    options: { lively: 'Lively', still: 'Still', off: 'Off' },
  },
};
