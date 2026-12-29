import { expect, test } from 'bun:test';
import { signInPage, toPlan } from './plan';

test('only OpenAI’s own page is opened', () => {
  const page = 'https://auth.openai.com/api/accounts/authorize?state=1';
  expect(signInPage({ url: page })).toBe(page);
  for (const url of ['http://auth.openai.com/', 'https://auth.openai.com.evil.example/', 'file:///a', '', 7]) {
    expect(signInPage({ url })).toBeUndefined();
  }
  expect(signInPage(null)).toBeUndefined();
});

test('a status that says nothing is signed out', () => {
  expect(toPlan(null)).toEqual({ signedIn: false, who: undefined, waiting: false, error: undefined, known: false });
  expect(toPlan({ signed_in: true, who: 'me@example.com', waiting: false, error: null, known: true }))
    .toEqual({ signedIn: true, who: 'me@example.com', waiting: false, error: undefined, known: true });
});
