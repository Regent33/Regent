export const gatekeeperKeys = {
  note: 'Sinasagot ni Jev ang mabibilis na tanong na oo/hindi at pumili-ng-isa para mas mabilis kumilos si Regent. Opsyonal ang OpenRouter key: kung wala, ang OpenRouter key mo sa Mga LLM provider ang gagamitin. Naka-off ito hangga’t hindi mo ino-on sa Settings → Mas mabilis na tool (Jev).',
  local: 'Computer na ito',
  localAbout:
    'Model na ikaw mismo ang nagpapatakbo, halimbawa sa Ollama o LM Studio. Walang lumalabas sa computer na ito at walang bayad. Sapat na ang maliit na model.',
  localModel: 'Model sa computer na ito',
  localPick: 'Pumili ng model. Nasa listahan ang mga naka-install dito.',
  localStopped:
    'Walang sumasagot na model server sa {url}. Simulan ang Ollama o LM Studio, saka buksan ulit ang page na ito.',
  localNone:
    'Tumatakbo ang model server pero wala pa itong model. Kumuha muna ng isa, halimbawa sa “ollama pull qwen3:1.7b”.',
  localHostHint:
    'Kapag walang laman, {default} ang gamit. Mga address lang sa computer na ito. LM Studio: http://localhost:1234/v1',
  primary: 'Provider',
  standby: 'Reserbang provider',
  none: 'Wala',
  model: 'Model ng {route}',
  noKey: 'Wala pang key para sa provider na ito.',
  invalid:
    'Mali ang settings ni Jev sa config.yaml ({why}), kaya naka-off ito. Ayusin ang mga ito, o patakbuhin ang “regent config unset gatekeeper” sa terminal.',
  apply: 'I-apply',
  advanced: '{route}: sariling host (advanced)',
  baseUrl: 'Base URL',
  baseUrlHint: 'Kapag walang laman, {default} ang gamit. HTTPS lang (o http papunta sa computer na ito). I-type ang “default” para ibalik sa dati.',
  test: 'I-test ang koneksyon',
  testHint: 'Nagpapadala ng isang gawa-gawang pangungusap, wala sa data mo, at sinasabi kung ano ang sumagot.',
  testButton: 'I-test',
  testing: 'Tine-test…',
  testOk: 'Sumagot ang {route} bilang {model} sa loob ng {ms} ms',
  testFailed: 'Hindi pumasa ang test: {why}',
  reasons: {
    no_key: 'Walang Jev key. Idagdag sa itaas ang TypeSafe key o isang OpenRouter key.',
    breaker: 'Naka-pause ang lahat ng ruta dahil sa mga huling pagpalya. Subukan ulit pagkaraan ng isang minuto.',
    busy: 'Pinababagal ni Jev si Regent. Subukan ulit mayamaya.',
    timeout: 'Walang sagot sa takdang oras.',
    budget: 'Ubos na ang budget ni Jev ngayong araw.',
    rate_limit: 'Naabot ang sariling limit ni Regent bawat minuto.',
    off: 'Naka-set ang REGENT_GATEKEEPER=off sa computer na ito.',
  },
} as const;

export const gatekeeperPanel = {
  title: 'Mas mabilis na tool (Jev)',
  description:
    'Sinasabi ni Jev, isang mabilis na model sa pagpapasya, kung anong tool ang kailangan ng isang tanong habang ginagawa na ito ni Regent. Puwede mo rin itong i-set gamit ang “regent gatekeeper” sa terminal.',
  modeLabel: 'Gamitin si Jev',
  voiceAbout:
    'Puwedeng mas maagang i-load ang mga tool na kailangan ng isang tanong, sa Butler at Regent kahit saan. Naka-off hangga’t hindi mo ino-on. Hindi ginagamit sa mga Live AI model.',
  voiceOpen: 'I-set up si Jev',
  modes: {
    off: { name: 'Naka-off', about: 'Walang ipinapadala kay Jev.' },
    shadow: {
      name: 'Magmasid',
      about: 'Kinokonsulta si Jev sa bawat tanong at itinatala ang mga sagot niya. Ganoon pa rin gumana si Regent.',
    },
    on: {
      name: 'Naka-on',
      about: 'Kapag sinabi ni Jev na kailangan ng tanong ang tool na hindi pa naka-load, ilo-load agad ito ni Regent.',
    },
  },
  callsLabel: 'Gamitin sa mga call',
  callsAbout: 'Butler at Regent kahit saan. Pupunta rin kay Jev ang simula ng bawat tanong mo roon.',
  callsNeedMode: 'Butler at Regent kahit saan. Piliin muna ang Magmasid o Naka-on.',
  consentTitle: 'Bago mo ito i-on',
  agree: 'Sumang-ayon at i-on',
  cancel: 'Mamaya na',
  whereTitle: 'Kung saan tumatakbo si Jev',
  healthTitle: 'Kalagayan',
  route: 'Ruta',
  noKey: 'Wala pang key, magdagdag sa Mga API key',
  here: 'Sa computer na ito siya tumatakbo, kaya walang lumalabas.',
  noModel: 'Wala pang model, pumili ng isa sa itaas',
  paused: 'Naka-pause dahil sa mga pagpalya',
  today: 'Ngayon',
  todayLine: '{decisions} pasya, {fallbacks} ang hindi nagamit.{speed} {spend} ang nagastos.',
  typically: ' Karaniwang {ms} ms.',
  spent: '{spent} sa {budget}',
  recentTitle: 'Mga huling pasya',
  recentNone: 'Wala pa. Piliin ang Magmasid o Naka-on, tapos magtanong kay Regent ng kahit ano.',
  refresh: 'I-refresh',
  fellBack: 'hindi nagamit ({why})',
  late: 'sumagot, pero huli na para magamit',
  answered: 'sumagot',
  killSwitch: 'Naka-set ang REGENT_GATEKEEPER=off sa computer na ito, kaya mananatili itong naka-off.',
  drift: 'Sumagot si Jev bilang {model}, hindi ang nakapirming bersyon.',
  speed:
    'Hindi kailanman hinihintay ni Regent si Jev. Nakakatipid ng isang hakbang ang tanong na kailangan ng dagdag na tool (panahon, paalala, dokumento); ang iba ay kasimbilis pa rin ng dati.',
} as const;
