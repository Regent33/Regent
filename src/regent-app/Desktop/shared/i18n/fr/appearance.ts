export const appearance = {
  title: 'Apparence',
  description: 'L’allure de Regent sur cet appareil.',
  language: { label: 'Langue', hint: 'La langue de l’App. Regent, lui, répond dans la vôtre.', system: 'Comme l’ordinateur' },
  themeLabel: 'Thème',
  themes: { light: 'Clair', dark: 'Sombre', system: 'Comme l’ordinateur' },
  call: {
    label: 'En appel avec Butler',
    hint: 'Ce que vous voyez pendant que vous parlez tous les deux.',
    options: { face: 'Regent en points', voice: 'Voix' },
  },
  who: {
    label: 'Le personnage de Butler',
    hint: 'Le visage et la voix changent ensemble.',
    options: { him: 'Lui', her: 'Elle' },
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
    label: 'Regent en points sur les nouvelles discussions',
    hint: 'Il regarde par-dessus le bord inférieur de la page.',
  },
  dots: {
    label: 'Points',
    hint: 'Les points animés suivent votre pointeur et ondulent quand Regent travaille. Désactivés, ils cachent aussi Regent en points.',
    options: { lively: 'Animés', still: 'Fixes', off: 'Désactivés' },
  },
} as const;
