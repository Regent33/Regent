export const appearance = {
  title: 'Itsura',
  description: 'Ang itsura ng Regent sa device na ito.',
  language: { label: 'Wika', hint: 'Ang wika ng App. Si Regent mismo ay sumasagot sa wika mo.', system: 'Kapareho ng computer mo' },
  themeLabel: 'Tema',
  themes: { light: 'Maliwanag', dark: 'Madilim', system: 'Kapareho ng computer mo' },
  call: {
    label: 'Kapag ka-call si Butler',
    hint: 'Ang nakikita mo habang nag-uusap kayong dalawa.',
    options: { face: (name: string) => `${name} na mga tuldok`, voice: 'Boses' },
  },
  who: {
    label: 'Ang karakter ni Butler',
    hint: 'Mukha at boses ng lalaki ang kay Regent, ng babae ang kay Ruth.',
    options: { him: 'Regent', her: 'Ruth' },
  },
  glass: { label: 'Malabong salamin', hint: 'Bahagyang tumatagos ang desktop mo sa mga panel sa gilid.' },
  picture: {
    label: 'Larawan ni Regent',
    hint: 'Nasa tabi ng pangalan, sa kaliwang itaas.',
    options: { glasses: 'Salamin', icon: 'Icon ng App' },
  },
  foldOnCalls: {
    label: 'Itago ang kaliwang panel kapag may call',
    hint: 'Kay Butler ang buong window. Ibinabalik ng button sa kaliwang itaas ang panel.',
  },
  newChats: {
    label: (name: string) => `${name} na mga tuldok sa mga bagong chat`,
    hint: 'Sumisilip siya mula sa ibabang gilid ng page.',
  },
  dots: {
    label: 'Mga tuldok',
    hint: 'Sinusundan ng masiglang tuldok ang pointer mo at umaalon habang nagtatrabaho si Regent. Kapag naka-off, nakatago rin ang Regent na mga tuldok.',
    options: { lively: 'Masigla', still: 'Steady', off: 'Naka-off' },
  },
} as const;
