import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { PlanState } from '@/shared/state/chatGptPlan';
import { isPlanKey } from '../viewmodels/useApiKeys';
import { PlansPanel } from './PlansSection';

const vm = { busy: false } as PlanState;
const page = (owned: boolean) => renderToStaticMarkup(<PlansPanel vm={vm} owned={owned}><p>a row</p></PlansPanel>);

test('the subscriptions fold, and their keys fold in them until one is set', () => {
  expect(page(false).match(/aria-expanded="(true|false)"/g)).toEqual(['aria-expanded="true"', 'aria-expanded="false"']);
  expect(page(false)).not.toContain('a row');
  expect(page(true)).toContain('a row');
});

test('a second key of a plan stays with the plan', () => {
  expect(['OPENCODE_API_KEY', 'STEPFUN_API_KEY_2', 'MINIMAX_API_KEY'].map(isPlanKey)).toEqual([true, true, false]);
});
