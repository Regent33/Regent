export const core = {
  home: {
    wordmark: 'REGENT',
    pitch: 'Handang maglingkod.',
    starters: [
      { label: 'Planuhin ang linggo ko', text: 'Planuhin ang linggo ko mula sa calendar ko' },
      { label: 'Gawing PDF ang notes', text: 'Gawing isang pahinang PDF ang mga note na ito' },
      { label: 'Bantayan ang web page', text: 'Sabihan mo ako kapag nagbago ang web page na ito: ' },
    ],
  },
  needsModel: {
    text: 'Kailangan ni Regent ng model para makasagot. Gumamit ng galing sa provider, o ng tumatakbo sa computer na ito.',
    key: 'Magdagdag ng key',
    local: 'Gamitin ang computer na ito',
    choose: 'Pumili ng model',
  },
  ui: {
    loading: 'Nagtatrabaho',
    errorTitle: 'May nangyaring mali',
    stopped: 'Huminto ang page na ito',
    stoppedAbout: 'Tuloy ang iba pang bahagi ni Regent. Nasa log ang dahilan.',
    loadAgain: 'I-load ulit',
    comingSoon: 'Nasa plano ang page na ito, pero hindi pa nagagawa.',
  },
  pages: {
    skills: 'Mga skill, tool at connector',
    settings: 'Settings',
  },
  splash: {
    connecting: 'Kumokonekta',
  },
  media: {
    openSettings: 'Buksan ang Windows settings',
    tryAgain: 'Subukan ulit',
    unnamed: {
      microphone: (n: number): string => `Mikropono ${n}`,
      camera: (n: number): string => `Camera ${n}`,
    },
    microphone: {
      blocked:
        'Hinaharang ng Windows ang mikropono. I-on ang microphone access at ang “Let desktop apps access your microphone”, tapos subukan ulit.',
      missing: 'Walang nakitang mikropono. Magsaksak ng isa, o pumili ng iba sa Settings → Boses.',
      busy: 'Ginagamit ng ibang app ang mikropono. Isara iyon at subukan ulit.',
      other: 'Hindi mapagana ang mikropono. Subukan ulit, o pumili ng iba sa Settings → Boses.',
      silent:
        'Walang tunog mula sa “{device}”. Piliin ang mikropono mo sa Settings → Boses, o gawin itong default recording device ng Windows.',
    },
    camera: {
      blocked:
        'Hinaharang ng Windows ang camera. I-on ang camera access at ang “Let desktop apps access your camera”, tapos subukan ulit.',
      missing: 'Walang nakitang camera. Magsaksak ng isa, o pumili ng iba sa Settings → Boses.',
      busy: 'Ginagamit ng ibang app ang camera. Isara iyon at subukan ulit.',
      other: 'Hindi mapagana ang camera. Subukan ulit, o pumili ng iba sa Settings → Boses.',
    },
  },
  /** The clock and the month beside a time and a day. */
  time: {
    pickTime: 'Pumili ng oras',
    pickDay: 'Pumili ng araw',
    hours: 'Mga oras',
    minutes: 'Mga minuto',
    hour: (h: string): string => `Alas ${h}`,
    minute: (m: number): string => `${m} minuto`,
    half: 'Kalahati ng araw',
    earlier: 'Nakaraang buwan',
    later: 'Susunod na buwan',
    today: 'Ngayon',
  },
  contextMenu: {
    cut: 'I-cut',
    copy: 'Kopyahin',
    paste: 'I-paste',
    selectAll: 'Piliin lahat',
    failed: (action: string): string => `Hindi gumana ang “${action}”. Tingnan ang napili o gamitin ang keyboard shortcut.`,
  },
} as const;
