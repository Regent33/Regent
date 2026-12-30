import { expect, test } from 'bun:test';
import { modelName } from './displayModel';

test('a model goes by the name its maker gives it', () => {
  const names: Record<string, string> = {
    'openai/gpt-6.1-terra': 'GPT-6.1 Terra',
    'claude-sonnet-5-6': 'Claude Sonnet 5.6',
    'anthropic/claude-fable-5.2': 'Claude Fable 5.2',
    'claude-haiku-4-5-20251001': 'Claude Haiku 4.5',
    'claude-opus-5': 'Claude Opus 5',
    'gpt-4o-mini': 'GPT-4o Mini',
    'gpt-oss-120b': 'GPT-OSS 120B',
    'minimax/minimax-m3': 'MiniMax M3',
    'accounts/fireworks/models/kimi-k3p1-pro': 'Kimi K3.1 Pro',
    'accounts/fireworks/models/glm-5p3-flash': 'GLM 5.3 Flash',
    'deepseek-ai/DeepSeek-V4.1-Flash': 'DeepSeek V4.1 Flash',
    'google/gemma-4-26b-a4b-it': 'Gemma 4 26B A4B IT',
    'nvidia/nvidia/nemotron-3-ultra-550b-a55b': 'Nemotron 3 Ultra 550B A55B',
    'z-ai/glm-5.3-flash:free': 'GLM 5.3 Flash (free)',
    'qwen3:8b': 'Qwen3 8B',
    'deepseek-chat': 'DeepSeek Chat',
    'google/gemini-helium': 'Gemini Helium',
    'tencent/hy4.1-flash': 'Hy4.1 Flash',
    'meta/muse-ember-1.1': 'Muse Ember 1.1',
    'stepfun/step-5': 'Step 5',
  };
  for (const [id, name] of Object.entries(names)) expect(modelName(id)).toBe(name);
});

test('an id nobody here knows stays as it is', () => {
  for (const id of ['m1', 'my-finetune_v2.gguf', 'constructor', '']) expect(modelName(`mine/${id}`)).toBe(id);
});
