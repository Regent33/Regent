// Reading and writing the two vision routes in speech.vision.
import { expect, test } from 'bun:test';
import { appliedRoute, withRoute } from './useVisionRoute';

test('each route reads as its provider and model, or as following', () => {
  const section = { provider: 'openrouter', model: 'z-ai/glm-5.3-flash', point_provider: '', point_model: 'x' };
  expect(appliedRoute(section, 'vision')).toEqual({ provider: 'openrouter', model: 'z-ai/glm-5.3-flash' });
  expect(appliedRoute(section, 'point')).toEqual({ provider: 'same', model: '' });
  expect(appliedRoute({}, 'vision')).toEqual({ provider: 'auto', model: '' });
});

test('setting one route keeps the other and everything else', () => {
  const section = { input_mode: 'auto', provider: 'openrouter', model: 'glm', download_timeout: 30 };
  expect(withRoute(section, 'point', 'ollama', ' qwen3-vl ')).toEqual({
    ...section,
    point_provider: 'ollama',
    point_model: 'qwen3-vl',
  });
});

test('following clears a route: auto for vision, empty for pointing', () => {
  const section = { provider: 'openrouter', model: 'glm', point_provider: 'ollama', point_model: 'q' };
  expect(withRoute(section, 'point', 'same', 'q')).toEqual({ ...section, point_provider: '', point_model: '' });
  expect(withRoute(section, 'vision', 'auto', 'glm')).toEqual({ ...section, provider: 'auto', model: '' });
});
