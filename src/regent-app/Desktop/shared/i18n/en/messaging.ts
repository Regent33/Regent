const chats = (n: number) => (n === 1 ? '1 chat' : `${n} chats`);

export const messaging = {
  messaging: {
    title: 'Messaging',
    about: 'Talk to Regent from the apps you already use.',
    /** Under an app's name: is it set up, and how many chats came in over it. */
    state: (setUp: boolean, count: number) =>
      setUp ? `Set up, ${count === 0 ? 'no chats yet' : chats(count)}` : `${chats(count)}, setup not complete`,
    open: 'Open',
    add: 'Add an app',
    setup: 'Setup',
    fields:
      'These are saved once, for all your profiles. Restart messaging to apply them, and check who may write to Regent before you use it.',
    telegram: [
      'In Telegram, send /newbot to BotFather. It asks for a name and gives you a token.',
      'Paste that token below and save it.',
      'On the Messaging page, switch on “Answer in my messaging apps”. If it is on already, restart messaging.',
      'Write to your new bot. It tells you your number. Save that number in the second field below, and restart messaging.',
    ],
    openBot: 'Open BotFather',
    guide: 'Open the guide',
    check: 'Check what is saved',
    missing: (names: string) => `Still needed: ${names}`,
    present: 'Everything it needs is saved. This does not test the connection.',
    wechat: 'Save the encoding AES key too. Without it WeChat doesn’t prove who wrote a message, so everybody there is a guest, you included.',
    messages: (n: number) => (n === 1 ? '1 message' : `${n} messages`),
    restart: 'Restart messaging',
    gateway: {
      title: 'Answer in my messaging apps',
      starting: 'Starting…',
      stopping: 'Stopping…',
      running: (apps: string) => `On. Regent answers in ${apps}, also while this App is closed.`,
      stopped: 'Off. Nobody gets an answer from Regent there.',
      failed: 'Not running.',
      unknown: 'Looking how it is doing…',
      model: 'Model for these chats',
      modelAbout: 'A change holds from the next answer on, no restart needed.',
      sameModel: 'The same as in the App',
      atLogin: 'Start when I sign in',
      atLoginAbout: 'It then runs from the moment you sign in to this computer.',
      address: (where: string) => `Apps that send to a web address, such as Slack and WhatsApp, reach Regent at ${where}. Point your tunnel there.`,
      /** The same in a few words, for the status bar. */
      brief: {
        refused: (app: string) => `${app} needs a new key`,
        busy: (app: string) => `${app} is in use elsewhere`,
        offline: (app: string) => `${app} can’t be reached`,
        address: 'Another program blocks messaging',
        config: 'Messaging settings don’t work',
        noProgram: 'Messaging is missing a part',
        ended: 'Messaging stopped by itself',
      },
      fix: 'Fix it',
      leaveOff: 'Leave it off',
      why: {
        nothingSetUp: 'No app is set up yet. Add one below, then switch this on.',
        refused: (app: string) => `${app} refused the key. Save a new one below, then switch this on.`,
        busy: (app: string) => `Another program is using the same ${app} bot. Stop that one first.`,
        offline: (app: string) => `${app} can’t be reached right now. Regent keeps trying.`,
        address: (where: string) => `Another program uses ${where}, where some apps send their messages. Close that program.`,
        config: 'The settings can’t be used as they are.',
        noProgram: 'A part of Regent is missing here. Install him again.',
        ended: 'It stopped by itself. Switch it on again.',
      },
    },
  },
} as const;
