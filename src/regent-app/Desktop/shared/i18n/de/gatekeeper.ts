export const gatekeeperKeys = {
  note: 'Jev beantwortet schnelle Ja/Nein-Fragen und Auswahlfragen, damit Regent schneller handeln kann. Der OpenRouter-Schlüssel ist freiwillig: Ohne ihn gilt dein OpenRouter-Schlüssel aus LLM-Anbieter. Jev bleibt aus, bis du ihn unter Einstellungen → Schnellere Tools (Jev) einschaltest.',
  local: 'Dieser Computer',
  localAbout:
    'Ein Modell, das du selbst betreibst, zum Beispiel mit Ollama oder LM Studio. Nichts verlässt diesen Computer, und es kostet nichts. Ein kleines Modell reicht.',
  localModel: 'Modell auf diesem Computer',
  localPick: 'Wähle ein Modell. In der Liste stehen die hier installierten.',
  localStopped:
    'Unter {url} antwortet kein Modellserver. Starte Ollama oder LM Studio und öffne diese Seite dann neu.',
  localNone:
    'Der Modellserver läuft, hat aber noch keine Modelle. Lade zuerst eins, zum Beispiel mit „ollama pull qwen3:1.7b“.',
  localHostHint:
    'Leer nimmt {default}. Nur Adressen auf diesem Computer. LM Studio: http://localhost:1234/v1',
  primary: 'Anbieter',
  standby: 'Ersatzanbieter',
  none: 'Keiner',
  model: 'Modell für {route}',
  noKey: 'Für diesen Anbieter ist noch kein Schlüssel da.',
  invalid:
    'Die Einstellungen für Jev in config.yaml sind ungültig ({why}), deshalb ist er aus. Berichtige sie oder starte „regent config unset gatekeeper“ in einem Terminal.',
  apply: 'Anwenden',
  advanced: '{route}: eigener Host (für Profis)',
  baseUrl: 'Basis-URL',
  baseUrlHint: 'Leer nimmt {default}. Nur HTTPS (oder http zu diesem Computer). Tippe „default“ zum Zurücksetzen.',
  test: 'Verbindung testen',
  testHint: 'Sendet einen erfundenen Satz, nichts von deinen Daten, und meldet, wer geantwortet hat.',
  testButton: 'Testen',
  testing: 'Testet…',
  testOk: '{route} hat als {model} in {ms} ms geantwortet',
  testFailed: 'Test fehlgeschlagen: {why}',
  reasons: {
    no_key: 'Kein Schlüssel für Jev. Trage oben den TypeSafe-Schlüssel oder einen OpenRouter-Schlüssel ein.',
    breaker: 'Alle Wege pausieren nach den letzten Ausfällen. Versuche es in einer Minute nochmal.',
    busy: 'Jev hat Regent gebeten, langsamer zu machen. Versuche es gleich nochmal.',
    timeout: 'Keine Antwort in der Zeit.',
    budget: 'Das Budget für Jev für heute ist aufgebraucht.',
    rate_limit: 'Das eigene Limit von Regent pro Minute ist erreicht.',
    off: 'REGENT_GATEKEEPER=off ist auf diesem Computer gesetzt.',
  },
} as const;

export const gatekeeperPanel = {
  title: 'Schnellere Tools (Jev)',
  description:
    'Jev, ein schnelles Entscheidungsmodell, sagt, welche Tools eine Frage braucht, während Regent schon daran arbeitet. Du kannst das auch mit „regent gatekeeper“ in einem Terminal einstellen.',
  modeLabel: 'Jev nutzen',
  voiceAbout:
    'Kann die Tools für eine Frage früher laden, in Butler und Regent überall. Aus, bis du es einschaltest. Gilt nicht für Live-KI-Modelle.',
  voiceOpen: 'Jev einstellen',
  modes: {
    off: { name: 'Aus', about: 'Es geht nichts an Jev.' },
    shadow: {
      name: 'Zusehen',
      about: 'Jev wird zu jeder Frage befragt, und seine Antworten werden notiert. Regent arbeitet genau wie bisher.',
    },
    on: {
      name: 'An',
      about: 'Sagt Jev, dass eine Frage ein noch nicht geladenes Tool braucht, lädt Regent es sofort.',
    },
  },
  callsLabel: 'Bei Anrufen nutzen',
  callsAbout: 'Butler und Regent überall. Auch dort geht der Anfang jeder Frage an Jev.',
  callsNeedMode: 'Butler und Regent überall. Wähle zuerst Zusehen oder An.',
  consentTitle: 'Bevor du es einschaltest',
  agree: 'Zustimmen und einschalten',
  cancel: 'Später',
  whereTitle: 'Wo Jev läuft',
  healthTitle: 'Zustand',
  route: 'Weg',
  noKey: 'Noch kein Schlüssel, trage einen unter API-Schlüssel ein',
  here: 'Er läuft auf diesem Computer, es verlässt ihn also nichts.',
  noModel: 'Noch kein Modell, wähle oben eins',
  paused: 'Pausiert nach Ausfällen',
  today: 'Heute',
  todayLine: '{decisions} Entscheidungen, {fallbacks} ungenutzt.{speed} {spend} ausgegeben.',
  typically: ' Meist {ms} ms.',
  spent: '{spent} von {budget}',
  recentTitle: 'Letzte Entscheidungen',
  recentNone: 'Noch keine. Wähle Zusehen oder An und frag Regent etwas.',
  refresh: 'Neu laden',
  fellBack: 'ungenutzt ({why})',
  late: 'geantwortet, aber zu spät',
  answered: 'geantwortet',
  killSwitch: 'REGENT_GATEKEEPER=off ist auf diesem Computer gesetzt, deshalb bleibt er aus.',
  drift: 'Jev hat als {model} geantwortet, nicht mit der festgelegten Version.',
  speed:
    'Regent wartet nie auf Jev. Eine Frage, die ein zusätzliches Tool braucht (Wetter, Erinnerungen, Dokumente), spart einen Schritt; jede andere dauert so lange wie bisher.',
} as const;
