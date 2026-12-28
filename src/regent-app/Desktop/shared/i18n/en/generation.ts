/** Settings → Image, video, sound. */
export const generation = {
  title: 'Image, video, sound',
  description:
    'Who makes pictures, AI video clips, music and sounds. The ones on your own computer are free and work offline. The online ones cost money, so Regent shows the price and asks first, even in Auto mode. Videos made with Regent Create cost nothing and need none of this.',
  image: 'Pictures',
  video: 'AI video clips',
  audio: 'Music and sounds',
  provider: 'Provider',
  providers: {
    '': 'Ask me each time',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'ChatGPT plan (through Codex)',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI (free, on your computer)',
    webui: 'Stable Diffusion WebUI (free, on your computer)',
    localai: 'LocalAI (free, on your computer)',
    custom: 'My own address',
  },
  planHint:
    'Made by OpenAI’s own Codex program on this computer, signed in with your ChatGPT account. Pictures use some of your plan’s Codex limit and cost nothing extra. No ChatGPT plan makes video.',
  model: 'Model',
  modelHint: 'Its exact name in the provider’s model list.',
  modelPlaceholder: 'maker/model',
  running: 'Running at {address}.',
  notRunning: 'Not running.',
  example: 'e.g. {name}',
  checkAgain: 'Check again',
  /** What to type for the ones on the person's own computer. */
  own: {
    comfyui: {
      model: 'Workflow',
      modelHint:
        'In ComfyUI choose Export (API), write {{prompt}} where the text goes ({{lyrics}} for a song’s words), and save it as a .json file in the workflows folder inside Regent’s own folder (.regent). Type the file’s name here, without .json.',
      addressHint: 'Leave it empty if ComfyUI runs on this computer at its usual address.',
    },
    webui: {
      model: 'Checkpoint',
      modelHint: 'Its name as the WebUI window shows it. Forge and SD.Next work too.',
      addressHint:
        'Start the WebUI with --api. Leave this empty if it runs on this computer at its usual address.',
    },
    localai: {
      model: 'Model',
      modelHint: 'The name of a model you installed in LocalAI for this.',
      addressHint: 'Leave it empty if LocalAI runs on this computer at its usual address.',
    },
  },
  address: 'Address',
  addressHint:
    'A server that takes OpenAI’s image requests. If it needs a key, save it in API Keys under Image generation providers.',
  keysTitle: 'Keys',
  apply: 'Apply',
} as const;
