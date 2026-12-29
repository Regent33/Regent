export const appearance = {
  title: 'Apariencia',
  description: 'Cómo se ve Regent en este dispositivo.',
  language: { label: 'Idioma', hint: 'El idioma de la App. Regent te responde en el tuyo.', system: 'Como tu equipo' },
  themeLabel: 'Tema',
  themes: { light: 'Claro', dark: 'Oscuro', system: 'Como tu equipo' },
  call: {
    label: 'En una llamada con Butler',
    hint: 'Lo que ves mientras hablan los dos.',
    options: { face: (name: string) => `${name} en puntos`, voice: 'Voz' },
  },
  who: {
    label: 'El personaje de Butler',
    hint: 'Regent tiene cara y voz de hombre; Ruth, de mujer.',
    options: { him: 'Regent', her: 'Ruth' },
  },
  glass: { label: 'Cristal esmerilado', hint: 'Tu escritorio se adivina a través de los paneles laterales.' },
  picture: {
    label: 'La imagen de Regent',
    hint: 'Junto al nombre, arriba a la izquierda.',
    options: { glasses: 'Gafas', icon: 'Icono de la App' },
  },
  foldOnCalls: {
    label: 'Ocultar el panel izquierdo en llamadas',
    hint: 'Butler ocupa toda la ventana. El botón de arriba a la izquierda devuelve el panel.',
  },
  newChats: {
    label: (name: string) => `${name} en puntos en los chats nuevos`,
    hint: 'Se asoma por el borde inferior de la página.',
  },
  dots: {
    label: 'Puntos',
    hint: 'Los puntos animados siguen tu puntero y ondean mientras Regent trabaja. Si los apagas, también se oculta el Regent en puntos.',
    options: { lively: 'Animados', still: 'Quietos', off: 'Apagados' },
  },
} as const;
