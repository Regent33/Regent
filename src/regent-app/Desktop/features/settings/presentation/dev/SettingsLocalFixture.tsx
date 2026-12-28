'use client';
// `/dev/settings`: the Model picker, old chats, API key rows and Local models on
// made-up data, for screenshots without the desktop shell's engine. Dev builds
// only (wired behind import.meta.env.DEV in app/main.tsx). ?theme=light|dark
import { useEffect } from 'react';
import { t } from '@/shared/i18n/t';
import { setMode } from '@/shared/state/theme';
import { Section } from '@/features/settings/presentation/primitives';
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import { GenerationPanel } from '@/features/settings/presentation/GenerationSection';
import { ImportChatsPanel } from '@/features/settings/presentation/ImportChats';
import { LocalModelsPanel } from '@/features/settings/presentation/LocalModelsSection';
import { MainModelPicker } from '@/features/settings/presentation/MainModelPicker';
import { toLocalServer, type LocalServer } from '@/features/settings/domain/localServers';
import { toKey, type ApiKeysState, type EnvKey } from '@/features/settings/viewmodels/useApiKeys';
import { getPath } from '@/features/settings/viewmodels/configPath';
import type { ChatImport } from '@/features/settings/viewmodels/useChatImport';
import type { ConfigState } from '@/features/settings/viewmodels/useConfig';
import type { LocalServersState } from '@/features/settings/viewmodels/useLocalServers';
import type { MainModelsState } from '@/features/settings/viewmodels/useMainModels';

const noop = () => {};
const row = (kind: string, label: string, name: string, port: number, extra: Record<string, unknown>) => ({
  kind, label, name, add_as: kind, base_url: `http://localhost:${port}`, running: false, models: [],
  start: 'start it', ...extra,
});
const SERVERS = [
  row('lmstudio', 'LM Studio (local)', 'LM Studio', 1234, { start: 'lms server start', load: 'lms load <model>' }),
  row('llamacpp', 'llama.cpp (local)', 'llama.cpp server', 8080, { start: 'llama-server -m <model.gguf>' }),
  row('vllm', 'vLLM (local)', 'vLLM', 8000, { start: 'vllm serve <model>' }),
  row('litellm', 'LiteLLM proxy (local)', 'LiteLLM proxy', 4000, { start: 'litellm --model <model>' }),
  row('ollama', 'Ollama (local)', 'Ollama', 11434, {
    provider: 'ollama', running: true, models: ['llama3.2:latest', 'qwen2.5:7b'], start: 'ollama serve',
    load: 'ollama pull llama3.2',
  }),
].map(toLocalServer).filter((s): s is LocalServer => s !== undefined);

const local: LocalServersState = { servers: SERVERS, loading: false, refresh: noop, use: async () => true, remove: async () => {} };

const models: MainModelsState = {
  providers: [
    { name: 'openrouter', models: ['z-ai/glm-5.3-flash'], keyEnv: 'OPENROUTER_API_KEY' },
    { name: 'ollama', models: ['llama3.2:latest', 'qwen2.5:7b'] },
  ],
  primary: { provider: 'openrouter', model: 'z-ai/glm-5.3-flash' },
  fallbacks: [],
  loading: false,
  setPrimary: noop,
  setFallbacks: noop,
  refresh: noop,
  keySlotsFor: () => [],
  activateKey: noop,
};

const KEYS = [
  { name: 'OPENROUTER_API_KEY', label: 'OpenRouter', set: true, masked: '****9f2c', group: 'llm',
    hint: { shape: 'sk-or-…', url: 'https://openrouter.ai/settings/keys' } },
  { name: 'NVIDIA_API_KEY', label: 'NVIDIA (NIM)', group: 'llm',
    hint: { shape: 'nvapi-…', url: 'https://build.nvidia.com/settings/api-keys' } },
  { name: 'OLLAMA_API_KEY', label: 'Ollama Cloud', group: 'llm',
    hint: { shape: null, url: 'https://ollama.com/settings/keys' } },
  { name: 'HIGGSFIELD_API_KEY', label: 'Higgsfield key', group: 'video' },
  { name: 'LLAMACPP_API_KEY', label: 'llama.cpp (local)', group: 'local', hint: { shape: null, url: null } },
].map(toKey).filter((k): k is EnvKey => k !== undefined);

const generation = {
  image: { provider: 'openrouter', model: 'maker/paint-1' }, video: { provider: 'comfyui', model: '' },
  audio: { provider: 'localai', model: 'ace-step-turbo' },
};
const servers = [
  { provider: 'comfyui', base_url: 'http://127.0.0.1:8188', running: true, choices: ['wan', 'ltx'], start: '' },
  { provider: 'localai', base_url: 'http://127.0.0.1:8080', running: false, choices: [], start: 'Run: local-ai run' },
];
const cfg = { get: (path: string) => getPath({ generation }, path), set: noop } as unknown as ConfigState;
const keys = { keys: KEYS, save: noop, remove: noop } as unknown as ApiKeysState;

const OLD = [
  ['Fix the ferry timetable on phones', 'D:\\work\\harbour-site', 2, 'new'],
  ['Why does the map flicker when it loads', 'D:\\work\\harbour-site', 5, 'grown'],
  ['Write the opening hours in two languages', 'D:\\work\\harbour-site', 9, 'continued'],
  ['Add a page for the night boat', 'D:\\work\\harbour-site', 12, 'copied'],
  ['Move the bookings to the new database', 'D:\\work\\bookings-api', 20, 'new'],
  ['Explain this error from the payment test', 'D:\\work\\bookings-api', 26, 'new'],
  ['Plan a week of walks near Banaue', '', 40, 'new'],
] as const;
const imports: ChatImport = {
  step: 'choosing', tool: 'claude-code', progress: { done: 0, total: 0 },
  listing: {
    undo: 2,
    leftOut: [],
    chats: OLD.map(([title, project, days, state]) => ({
      id: title, title, state, usedAt: Date.now() - days * 86_400_000, ...(project !== '' && { project }),
    })),
  },
  look: noop, copy: noop, undo: noop, close: noop,
};

export function SettingsLocalFixture() {
  useEffect(() => {
    const theme = new URLSearchParams(window.location.search).get('theme');
    if (theme === 'light' || theme === 'dark') setMode(theme);
  }, []);
  return (
    <div className="h-full overflow-auto bg-bg">
      <Section title="Model" description="The main model applies to new sessions.">
        <MainModelPicker vm={models} local={local} />
      </Section>
      <Section title={t().settings.chat.title} description={t().settings.chat.description}>
        <ImportChatsPanel vm={imports} />
      </Section>
      <Section title="API Keys">
        {KEYS.map((k) => (
          <ApiKeyRow key={k.name} entry={k} saving={false} onSave={noop} onRemove={noop} />
        ))}
        <LocalModelsPanel vm={local} />
      </Section>
      <Section title={t().settings.generation.title} description={t().settings.generation.description}>
        <GenerationPanel cfg={cfg} keys={keys} local={{ servers, refresh: noop }} />
      </Section>
    </div>
  );
}
