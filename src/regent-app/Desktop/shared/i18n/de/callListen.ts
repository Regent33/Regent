export const callListen = {
  title: 'Sprache zu Text',
  hint: 'Wie Butler und Regent überall (Ctrl + Alt) dich hören. Auf diesem Computer ist es kostenlos, und deine Stimme bleibt hier. Ein Online-Dienst nutzt deinen eigenen Schlüssel.',
  providerLabel: 'Hört dich mit',
  whisperNote: 'Nutzt die Whisper-Größe und Sprache unten.',
  localLabel: 'Erkennung',
  localHint:
    'Automatisch hört Englisch mit Parakeet, das schneller ist und weniger Fehler macht. Es wird einmal geladen (etwa 500 MB), wenn Platz ist; solange hört Whisper zu. Andere Sprachen nutzen immer Whisper.',
  localAuto: 'Automatisch',
  localWhisper: 'Nur Whisper',
  privacy: 'Was du im Gespräch sagst, geht an {provider} und wird dort zu Text.',
  modelLabel: 'Modell',
  testLabel: 'Test',
  testHint: 'Sendet eine halbe Sekunde Stille an {provider}, um den Schlüssel zu prüfen, und meldet, wie lange es gedauert hat.',
  testButton: 'Testen',
  fallback:
    'Wenn {provider} ausfällt, hört diese Runde ein anderer Dienst, für den du einen Schlüssel hast, und zuletzt dieser Computer.',
} as const;
