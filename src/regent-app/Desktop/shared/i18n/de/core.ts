export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: 'Gemacht, um zu dienen.',
    starters: [
      { label: 'Woche planen', text: 'Plane meine Woche mit meinem Kalender' },
      { label: 'Notizen als PDF', text: 'Mach aus diesen Notizen ein PDF auf einer Seite' },
      { label: 'Website im Blick', text: 'Sag mir Bescheid, wenn sich diese Website ändert: ' },
    ],
  },
  needsModel: {
    text: 'Regent braucht ein Modell, um zu antworten. Nimm eins von einem Anbieter oder eins, das auf diesem Computer läuft.',
    key: 'Schlüssel hinzufügen',
    local: 'Diesen Computer nutzen',
    choose: 'Modell wählen',
  },
  ui: {
    loading: 'Arbeitet',
    errorTitle: 'Etwas ist schiefgelaufen',
    stopped: 'Diese Seite funktioniert nicht mehr',
    stoppedAbout: 'Der Rest von Regent läuft weiter. Der Grund steht im Protokoll.',
    loadAgain: 'Neu laden',
    comingSoon: 'Diese Seite ist geplant, aber noch nicht fertig.',
  },
  pages: {
    skills: 'Fähigkeiten, Tools und Konnektoren',
    settings: 'Einstellungen',
  },
  splash: {
    connecting: 'Verbindet',
  },
  media: {
    openSettings: 'Windows-Einstellungen',
    tryAgain: 'Nochmal',
    unnamed: {
      microphone: (n: number): string => `Mikrofon ${n}`,
      camera: (n: number): string => `Kamera ${n}`,
    },
    microphone: {
      blocked:
        'Windows blockiert das Mikrofon. Schalte den Mikrofonzugriff und „Desktop-Apps den Zugriff auf Ihr Mikrofon erlauben“ ein und versuche es nochmal.',
      missing: 'Kein Mikrofon gefunden. Schließe eins an oder wähle ein anderes unter Einstellungen → Stimme.',
      busy: 'Eine andere App nutzt das Mikrofon. Schließe sie und versuche es nochmal.',
      other: 'Das Mikrofon ließ sich nicht starten. Versuche es nochmal oder wähle ein anderes unter Einstellungen → Stimme.',
      silent:
        '„{device}“ sendet keinen Ton. Wähle dein Mikrofon unter Einstellungen → Stimme oder mach es in Windows zum Standardgerät für Aufnahmen.',
    },
    camera: {
      blocked:
        'Windows blockiert die Kamera. Schalte den Kamerazugriff und „Desktop-Apps den Zugriff auf Ihre Kamera erlauben“ ein und versuche es nochmal.',
      missing: 'Keine Kamera gefunden. Schließe eine an oder wähle eine andere unter Einstellungen → Stimme.',
      busy: 'Eine andere App nutzt die Kamera. Schließe sie und versuche es nochmal.',
      other: 'Die Kamera ließ sich nicht starten. Versuche es nochmal oder wähle eine andere unter Einstellungen → Stimme.',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: 'Uhrzeit wählen',
    pickDay: 'Tag wählen',
    hours: 'Stunden',
    minutes: 'Minuten',
    hour: (h: string): string => `${h} Uhr`,
    minute: (m: number): string => `${m} Minuten`,
    half: 'Tageshälfte',
    earlier: 'Voriger Monat',
    later: 'Nächster Monat',
    today: 'Heute',
  },
  contextMenu: {
    cut: 'Ausschneiden',
    copy: 'Kopieren',
    paste: 'Einfügen',
    selectAll: 'Alles wählen',
    failed: (action: string): string => `„${action}“ hat nicht geklappt. Prüfe die Auswahl oder nutze das Tastenkürzel.`,
  },
} as const;
