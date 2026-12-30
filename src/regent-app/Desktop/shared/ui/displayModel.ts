import { t } from '@/shared/i18n/t';

// Compacts a routed model id for DISPLAY only. The canonical id the deacon
// keeps is `<provider>/<model id>`, and some hosts' own model ids start with
// the provider's name (NVIDIA NIM serves `nvidia/nemotron-…`), which reads
// `nvidia/nvidia/nemotron-…`. The id stays whole for routing; what is shown
// names the provider once. Mirrors regent-cli's shared/ui/displayModel.ts.
export function displayModel(model: string): string {
  const [provider, vendor, ...rest] = model.split('/');
  if (provider && vendor === provider && rest.length > 0) {
    return [provider, ...rest].join('/');
  }
  return model;
}

/** Who runs it: the provider's name, and whatever else its host puts there. */
export function modelFrom(id: string): string | undefined {
  const from = displayModel(id).split('/').slice(0, -1).join('/');
  // Signed in to, so it goes by the plan's name.
  return from === 'chatgpt' ? t().settings.plans.name : from || undefined;
}

// The families whose ids follow one pattern, as their makers write them.
const FAMILY: Readonly<Record<string, string>> = {
  claude: 'Claude', codestral: 'Codestral', command: 'Command', deepseek: 'DeepSeek', devstral: 'Devstral', gemini: 'Gemini',
  gemma: 'Gemma', glm: 'GLM', gpt: 'GPT', granite: 'Granite', grok: 'Grok', hermes: 'Hermes', hy: 'Hy',
  inkling: 'Inkling', intellect: 'INTELLECT', kimi: 'Kimi', llama: 'Llama', longcat: 'LongCat',
  magistral: 'Magistral', mimo: 'MiMo', minimax: 'MiniMax', ministral: 'Ministral', mistral: 'Mistral', muse: 'Muse',
  nemotron: 'Nemotron', nova: 'Nova', olmo: 'OLMo', phi: 'Phi', qwen: 'Qwen', sonar: 'Sonar', step: 'Step',
  subq: 'SubQ',
};
const LETTERS: Readonly<Record<string, string>> = { oss: 'OSS', vl: 'VL', it: 'IT', ai: 'AI' };

function word(token: string): string {
  if (LETTERS[token] !== undefined) return LETTERS[token];
  // `120b`, `a55b`, `m3`, `v4.1`, `k3p1` (one host's way to write 3.1).
  if (/^[a-z]?\d+(x\d+)?b$/.test(token)) return token.toUpperCase().replace('X', 'x');
  if (/^[a-z]\d/.test(token)) return token.charAt(0).toUpperCase() + token.slice(1).replace(/(\d)p(\d)/, '$1.$2');
  if (/^\d/.test(token)) return token.replace(/^(\d+)p(\d)/, '$1.$2');
  return token.charAt(0).toUpperCase() + token.slice(1);
}

/** The name a person knows a model by: `openai/gpt-6.1-terra` is "GPT-6.1
 * Terra". An id of no known family (your own file, say) stays as it is. */
export function modelName(id: string): string {
  const own = id.split('/').at(-1) ?? id;
  const [base = '', tag] = own.split(':');
  const tokens = base.toLowerCase().split('-');
  const [, first = '', rest = ''] = /^([a-z]+)(.*)$/.exec(tokens[0] ?? '') ?? [];
  if (!Object.hasOwn(FAMILY, first)) return own;
  const family = FAMILY[first] + rest;
  const said = tokens
    .slice(1)
    .filter((x) => !/^20\d{6}$/.test(x)) // the day it was made
    .join(' ')
    .replace(/(^| )(\d{1,2}) (\d{1,2})(?= |$)/, '$1$2.$3') // claude-opus-5-6
    .split(' ')
    .filter((x) => x !== '')
    .map(word);
  // GPT is the one family written with its hyphen.
  const glue = first === 'gpt' && /^(\d|OSS)/.test(said[0] ?? '') ? '-' : ' ';
  const name = said.length === 0 ? family : family + glue + said.join(' ');
  if (tag === undefined) return name;
  return /\d/.test(tag) ? `${name} ${word(tag.toLowerCase())}` : `${name} (${tag})`;
}
