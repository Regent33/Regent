const chats = (n: number) => (n === 1 ? '1 Chat' : `${n} Chats`);

export const messaging = {
  messaging: {
    title: 'Messenger',
    about: 'Sprich mit Regent in den Apps, die du schon nutzt.',
    state: (setUp: boolean, count: number) =>
      setUp ? `Eingerichtet, ${count === 0 ? 'noch keine Chats' : chats(count)}` : `${chats(count)}, Einrichtung nicht fertig`,
    open: 'Öffnen',
    add: 'App hinzufügen',
    setup: 'Einrichten',
    fields:
      'Das wird einmal gespeichert und gilt für alle deine Profile. Starte Messenger neu, damit es gilt, und prüfe vorher, wer Regent schreiben darf.',
    telegram: [
      'Schick in Telegram /newbot an BotFather. Er fragt nach einem Namen und gibt dir ein Token.',
      'Füge das Token unten ein und speichere es.',
      'Schalte auf der Seite Messenger „In meinen Messengern antworten“ ein. Ist es schon an, starte Messenger neu.',
      'Schreib deinem neuen Bot. Er nennt dir deine Nummer. Speichere sie unten im zweiten Feld und starte Messenger neu.',
    ],
    openBot: 'BotFather öffnen',
    guide: 'Anleitung öffnen',
    check: 'Gespeichertes prüfen',
    missing: (names: string) => `Fehlt noch: ${names}`,
    present: 'Alles Nötige ist gespeichert. Die Verbindung wird damit nicht getestet.',
    messages: (n: number) => (n === 1 ? '1 Nachricht' : `${n} Nachrichten`),
    restart: 'Messenger neu starten',
    gateway: {
      title: 'In meinen Messengern antworten',
      starting: 'Startet…',
      stopping: 'Hält an…',
      running: (apps: string) => `An. Regent antwortet in ${apps}, auch wenn diese App zu ist.`,
      stopped: 'Aus. Dort bekommt niemand eine Antwort von Regent.',
      failed: 'Läuft nicht.',
      unknown: 'Sieht nach, wie es läuft…',
      model: 'Modell für diese Chats',
      modelAbout: 'Eine Änderung gilt ab der nächsten Antwort, ohne Neustart.',
      sameModel: 'Dasselbe wie in der App',
      atLogin: 'Beim Anmelden starten',
      atLoginAbout: 'Dann läuft es, sobald du dich an diesem Computer anmeldest.',
      address: (where: string) => `Apps, die an eine Webadresse senden, etwa Slack und WhatsApp, erreichen Regent unter ${where}. Leite deinen Tunnel dorthin.`,
      why: {
        nothingSetUp: 'Noch ist keine App eingerichtet. Füge unten eine hinzu und schalte es dann ein.',
        refused: (app: string) => `${app} hat den Schlüssel abgelehnt. Speichere unten einen neuen und schalte es dann ein.`,
        busy: (app: string) => `Ein anderes Programm nutzt denselben Bot in ${app}. Beende zuerst das andere.`,
        offline: (app: string) => `${app} ist gerade nicht erreichbar. Regent versucht es weiter.`,
        address: (where: string) => `Ein anderes Programm belegt ${where}, wohin manche Apps ihre Nachrichten senden. Schließe dieses Programm.`,
        config: 'Mit den Einstellungen, wie sie sind, geht es nicht.',
        noProgram: 'Hier fehlt ein Teil von Regent. Installiere ihn neu.',
        ended: 'Es hat von selbst aufgehört. Schalte es wieder ein.',
      },
    },
  },
} as const;
