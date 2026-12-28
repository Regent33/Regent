import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { ApiKeysState, EnvKey } from '../viewmodels/useApiKeys';
import type { ConfigState } from '../viewmodels/useConfig';
import { getPath } from '../viewmodels/configPath';
import type { GenerationServer } from '../viewmodels/useGenerationServers';
import { GenerationPanel, pickProvider } from './GenerationSection';

const key = (name: string, group: EnvKey['group']): EnvKey => ({ name, label: name, set: false, group });
const keys = {
  keys: [
    key('OPENROUTER_API_KEY', 'llm'), key('OPENROUTER_API_KEY', 'image'),
    key('OPENAI_API_KEY', 'llm'), key('HIGGSFIELD_API_KEY', 'video'),
  ],
  save: () => {}, remove: () => {},
} as unknown as ApiKeysState;

function html(generation?: object, servers: GenerationServer[] = []) {
  const cfg = { get: (path: string) => getPath({ generation }, path), set: () => {} } as unknown as ConfigState;
  return renderToStaticMarkup(<GenerationPanel cfg={cfg} keys={keys} local={{ servers, refresh: () => {} }} />);
}

test('nothing is chosen for the user, and it says Regent asks', () => {
  const page = html();
  expect(page.match(/<option[^>]*>Ask me each time/g)).toHaveLength(3);
  expect(page).not.toContain('aria-label="Model');
  expect(page).not.toContain('_API_KEY');
});

test('a chosen provider shows its model and its own key, once', () => {
  const page = html({
    image: { provider: 'openrouter', model: 'maker/paint' }, video: { provider: 'openrouter', model: 'maker/film' },
  });
  expect(page).toContain('value="maker/paint"');
  expect(page).toContain('value="maker/film"');
  expect(page.match(/aria-label="OPENROUTER_API_KEY"/g)).toHaveLength(1);
  expect(page).not.toContain('OPENAI_API_KEY');
});

test('only pictures can use OpenAI or your own address', () => {
  const page = html({ image: { provider: 'custom', model: 'sdxl', base_url: 'http://127.0.0.1:7860/v1' } });
  expect(page).toContain('value="http://127.0.0.1:7860/v1"');
  expect(page.match(/>OpenAI</g)).toHaveLength(1);
});

test('one on your own computer asks for no key, and says what to type', () => {
  const page = html({ image: { provider: 'webui', model: 'sdxl' }, video: { provider: 'comfyui', model: 'wan' } });
  expect(page).toContain('Checkpoint');
  expect(page).toContain('Start the WebUI with --api');
  expect(page).toContain('placeholder="http://127.0.0.1:7860"');
  expect(page).toContain('Export (API)');
  expect(page).toContain('placeholder="http://127.0.0.1:8188"');
  expect(page).not.toContain('_API_KEY');
  // The WebUI makes pictures only.
  expect(page.match(/<option[^>]*>Stable Diffusion WebUI/g)).toHaveLength(1);
});

test('it says whether the chosen server runs, and offers what it has', () => {
  const comfy = { provider: 'comfyui', base_url: 'http://127.0.0.1:8188', start: 'Open ComfyUI.' };
  const video = { provider: 'comfyui', model: '' };
  const on = html({ video }, [{ ...comfy, running: true, choices: ['wan', 'ltx'] }]);
  expect(on).toContain('Running at http://127.0.0.1:8188.');
  expect(on).toContain('<option value="wan">');
  const off = html({ video }, [{ ...comfy, running: false, choices: [] }]);
  expect(off).toContain('Not running. Open ComfyUI.');
  // Only for the one that is chosen.
  expect(html({}, [{ ...comfy, running: true, choices: [] }])).not.toContain('Running at');
});

test('music and sounds are made on your own computer only', () => {
  const page = html({ audio: { provider: 'localai', model: 'ace-step-turbo' } });
  expect(page).toContain('Music and sounds');
  expect(page).toContain('value="ace-step-turbo"');
  // Offered for all three; Higgsfield for pictures and clips.
  expect(page.match(/<option[^>]*>LocalAI/g)).toHaveLength(3);
  expect(page.match(/<option[^>]*>Higgsfield</g)).toHaveLength(2);
});

test('another provider never inherits the last one’s model', () => {
  const wrote: unknown[] = [];
  const cfg = { set: (...args: unknown[]) => wrote.push(args) } as unknown as ConfigState;
  pickProvider(cfg, 'video', 'higgsfield');
  expect(wrote).toEqual([['generation.video', { provider: 'higgsfield', model: '' }]]);
});
