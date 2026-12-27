export const appearance = {
  title: 'Aussehen',
  description: 'Wie Regent auf diesem Gerät aussieht.',
  language: { label: 'Sprache', hint: 'Die Sprache der App. Regent selbst antwortet in deiner.', system: 'Wie dein Computer' },
  themeLabel: 'Design',
  themes: { light: 'Hell', dark: 'Dunkel', system: 'Wie dein Computer' },
  call: {
    label: 'Im Gespräch mit Butler',
    hint: 'Was du siehst, während ihr beide redet.',
    options: { face: 'Regent in Punkten', voice: 'Stimme' },
  },
  who: {
    label: 'Butlers Figur',
    hint: 'Gesicht und Stimme wechseln zusammen.',
    options: { him: 'Er', her: 'Sie' },
  },
  glass: { label: 'Milchglas', hint: 'Dein Desktop schimmert sanft durch die Seitenleisten.' },
  picture: {
    label: 'Bild von Regent',
    hint: 'Steht neben dem Namen, oben links.',
    options: { glasses: 'Brille', icon: 'App-Symbol' },
  },
  foldOnCalls: {
    label: 'Linke Leiste bei Anrufen ausblenden',
    hint: 'Butler bekommt das ganze Fenster. Der Knopf oben links holt die Leiste zurück.',
  },
  newChats: {
    label: 'Regent in Punkten bei neuen Chats',
    hint: 'Er schaut über den unteren Rand der Seite.',
  },
  dots: {
    label: 'Punkte',
    hint: 'Lebhafte Punkte folgen deinem Zeiger und schlagen Wellen, während Regent arbeitet. Aus blendet auch Regent in Punkten aus.',
    options: { lively: 'Lebhaft', still: 'Ruhig', off: 'Aus' },
  },
} as const;
