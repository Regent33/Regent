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
    options: { face: (name: string) => `Dotted ${name}`, voice: 'Voice' },
  },
  who: {
    label: "Butler's character",
    hint: "Regent has a man's face and voice, Ruth a woman's.",
    options: { him: 'Regent', her: 'Ruth' },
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
    label: (name: string) => `Dotted ${name} on new chats`,
    hint: 'A look over the lower edge of the page.',
  },
  dots: {
    label: 'Dots',
    hint: 'Lively dots follow your pointer and ripple while Regent works. Off hides dotted Regent too.',
    options: { lively: 'Lively', still: 'Still', off: 'Off' },
  },
};
