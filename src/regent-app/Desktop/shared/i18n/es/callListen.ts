export const callListen = {
  title: 'Voz a texto',
  hint: 'Cómo te oyen Butler y Regent en todas partes (Ctrl + Alt). Escuchar en este equipo es gratis y tu voz se queda aquí. Un servicio en línea usa tu propia clave.',
  providerLabel: 'Te escucha con',
  whisperNote: 'Usa el tamaño y el idioma de Whisper de abajo.',
  localLabel: 'Reconocedor',
  localHint:
    'Automático oye el inglés con Parakeet, que es más rápido y se equivoca menos. Se descarga una vez (unos 500 MB) si hay espacio, y mientras tanto escucha Whisper. Los demás idiomas usan siempre Whisper.',
  localAuto: 'Automático',
  localWhisper: 'Solo Whisper',
  privacy: 'Lo que dices en una llamada se envía a {provider} para convertirlo en texto.',
  modelLabel: 'Modelo',
  testLabel: 'Prueba',
  testHint: 'Envía medio segundo de silencio a {provider} para comprobar la clave y dice cuánto tardó.',
  testButton: 'Probar',
  fallback:
    'Si {provider} falla, ese turno lo oye otro servicio de voz a texto del que tengas clave y, en último lugar, este equipo.',
} as const;
