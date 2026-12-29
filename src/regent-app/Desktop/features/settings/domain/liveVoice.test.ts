import { expect, test } from 'bun:test';
import { liveKeyRows } from './liveVoice';

test('live key settings reuse each slot once and exclude unrelated keys', () => {
  const key = {name: 'OPENAI_API_KEY', label:'OpenAI', set: true, group: 'llm' as const};
  const rows = liveKeyRows([key, key, {...key,name:'GEMINI_API_KEY_2'}, {...key,name:'OTHER_API_KEY'}]);
  expect(rows.map(k=>k.name)).toEqual(['OPENAI_API_KEY','GEMINI_API_KEY_2']);
});
