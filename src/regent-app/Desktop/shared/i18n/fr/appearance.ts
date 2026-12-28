export const appearance = {
  title: 'Apparence',
  description: 'L’allure de Regent sur cet appareil.',
  language: { label: 'Langue', hint: 'La langue de l’App. Regent, lui, répond dans la vôtre.', system: 'Comme l’ordinateur' },
  themeLabel: 'Thème',
  themes: { light: 'Clair', dark: 'Sombre', system: 'Comme l’ordinateur' },
  call: {
    label: 'En appel avec Butler',
    hint: 'Ce que vous voyez pendant que vous parlez tous les deux.',
    options: { face: (name: string) => `${name} en points`, voice: 'Voix' },
  },
  who: {
    label: 'Le personnage de Butler',
    hint: "Regent a le visage et la voix d'un homme, Ruth ceux d'une femme.",
    options: { him: 'Regent', her: 'Ruth' },
  },
  glass: { label: 'Verre dépoli', hint: 'Votre bureau transparaît doucement à travers les panneaux latéraux.' },
  picture: {
    label: 'L’image de Regent',
    hint: 'À côté du nom, en haut à gauche.',
    options: { glasses: 'Lunettes', icon: 'Icône de l’App' },
  },
  foldOnCalls: {
    label: 'Masquer le panneau gauche en appel',
    hint: 'Butler prend toute la fenêtre. Le bouton en haut à gauche ramène le panneau.',
  },
  newChats: {
    label: (name: string) => `${name} en points sur les nouvelles discussions`,
    hint: 'Un regard par-dessus le bord inférieur de la page.',
  },
  dots: {
    label: 'Points',
    hint: 'Les points animés suivent votre pointeur et ondulent quand Regent travaille. Désactivés, ils cachent aussi Regent en points.',
    options: { lively: 'Animés', still: 'Fixes', off: 'Désactivés' },
  },
} as const;
