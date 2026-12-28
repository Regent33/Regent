// Reasoning effort and thinking: the card in Chat and Create, and Settings → Model.
export const effort = {
  effort: {
    label: 'Reasoning effort',
    short: 'Effort',
    now: (level: string): string => `Reasoning effort: ${level}`,
    withModel: (model: string, level: string): string => `Model and effort: ${model}, ${level}`,
    names: { default: 'Default', low: 'Low', medium: 'Medium', high: 'High', xhigh: 'XHigh', max: 'Max', ultra: 'Ultra' },
    about: {
      default: 'The model decides how long to think.',
      low: 'Quick answers, little thinking.',
      medium: 'Thinks through everyday work.',
      high: 'Thinks longer. Slower, and can use more.',
      xhigh: 'Thinks much longer. Models without it use High.',
      max: 'Thinks longest, for the hardest work. Models without it use their highest level.',
      ultra: 'Plans first, shares big work between agents and checks the result before it answers. The slowest, and it costs the most.',
    },
    thinking: {
      label: 'Thinking',
      on: 'The model thinks before it answers.',
      off: 'Off.',
      /** What the model does when it is off (`model.get`). */
      without: {
        stops: 'Off. This model answers without thinking.',
        least: 'This model always thinks, so Regent asks for the least.',
        unknown: "Off, but Regent can't tell if this model can stop. It may still think.",
      },
      short: { stops: '', least: 'Always thinks a little', unknown: 'May still think' },
      waits: 'Kept for when Thinking is on again.',
    },
    /** The provider's quicker queue. `on`: what the current model does with it (`model.get`). */
    fast: {
      label: 'Fast mode',
      short: { yes: 'Costs more', tries: 'If it has one, costs more', no: 'Not on this model' },
      off: 'Answers at the normal speed and price.',
      on: {
        yes: "Answers come from the provider's fast queue. They cost more.",
        tries: "OpenRouter picks the model's fast hosts when it has any. They cost more.",
        no: 'This model has no fast mode, so nothing changes.',
      },
    },
    /** Several agents on one request. */
    swarm: {
      label: 'Swarm',
      on: (n: number) => `Regent shares bigger requests out between ${n} agents.`,
      off: 'Regent starts agents only when a request clearly needs them.',
      ultra: (n: number) => `Ultra shares its work out between ${n} agents.`,
      at: 'Agents at a time',
      fewer: 'Fewer agents',
      more: 'More agents',
      cost: 'More agents are faster and cost more.',
    },
    more: 'More',
    noThinking: 'No thinking',
    changeModel: 'Change model',
    back: 'Back to effort',
  },
} as const;
