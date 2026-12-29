export const generation = {
  title: 'Larawan, video, tunog',
  description:
    'Kung sino ang gumagawa ng mga larawan, AI video clip, musika at tunog. Libre ang mga nasa sarili mong computer at gumagana kahit walang internet. May bayad ang mga online, kaya ipinapakita muna ni Regent ang presyo at nagtatanong, kahit naka-Auto mode. Walang bayad ang mga video na ginawa sa Regent Create at hindi kailangan ang alinman dito.',
  image: 'Mga larawan',
  video: 'Mga AI video clip',
  audio: 'Musika at tunog',
  provider: 'Provider',
  providers: {
    '': 'Tanungin ako palagi',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'ChatGPT plan (sa Codex)',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI (libre, sa computer mo)',
    webui: 'Stable Diffusion WebUI (libre, sa computer mo)',
    localai: 'LocalAI (libre, sa computer mo)',
    custom: 'Sarili kong address',
  },
  planHint:
    'Gawa ng sariling Codex program ng OpenAI sa computer na ito, naka-sign in gamit ang ChatGPT account mo. Kumakain ang mga larawan ng Codex limit ng plan mo at walang dagdag na bayad. Walang ChatGPT plan na gumagawa ng video.',
  model: 'Model',
  modelHint: 'Ang eksaktong pangalan nito sa listahan ng model ng provider.',
  modelPlaceholder: 'maker/model',
  running: 'Tumatakbo sa {address}.',
  notRunning: 'Hindi tumatakbo.',
  example: 'hal. {name}',
  checkAgain: 'Tingnan ulit',
  own: {
    comfyui: {
      model: 'Workflow',
      modelHint:
        'Sa ComfyUI, piliin ang Export (API), isulat ang {{prompt}} kung saan ilalagay ang text ({{lyrics}} para sa titik ng kanta), at i-save ito bilang .json file sa folder na workflows sa loob ng sariling folder ni Regent (.regent). I-type dito ang pangalan ng file, walang .json.',
      addressHint: 'Iwang walang laman kung tumatakbo ang ComfyUI sa computer na ito sa karaniwang address nito.',
    },
    webui: {
      model: 'Checkpoint',
      modelHint: 'Ang pangalan nito ayon sa window ng WebUI. Gumagana rin ang Forge at SD.Next.',
      addressHint:
        'Simulan ang WebUI na may --api. Iwang walang laman kung tumatakbo ito sa computer na ito sa karaniwang address nito.',
    },
    localai: {
      model: 'Model',
      modelHint: 'Ang pangalan ng model na in-install mo sa LocalAI para dito.',
      addressHint: 'Iwang walang laman kung tumatakbo ang LocalAI sa computer na ito sa karaniwang address nito.',
    },
  },
  address: 'Address',
  addressHint:
    'Isang server na tumatanggap ng mga image request ng OpenAI. Kung kailangan nito ng key, i-save ito sa Mga API key, sa ilalim ng Mga provider ng larawan.',
  keysTitle: 'Mga key',
  apply: 'I-apply',
} as const;
