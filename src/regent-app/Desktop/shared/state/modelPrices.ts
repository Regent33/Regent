// What models cost, for the places where one is chosen. Only OpenRouter
// publishes prices; the engine asks its public list once a day.
import { useEffect } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import { createStore, useStore } from '@/shared/state/store';

/** Provider name → model id → dollars for a million tokens [read, written]. */
export type Prices = Readonly<Record<string, Readonly<Record<string, readonly [number, number]>>>>;

const NONE: Prices = {};
const store = createStore<{ prices: Prices }>({ prices: NONE });
let asked = false;

export function usePrices(): Prices {
  useEffect(() => {
    if (asked || !isTauri()) return;
    asked = true;
    void deaconRequest<Prices>('providers.prices', {}).then((r) => {
      // Not there now (offline, an older engine): the next page asks again.
      if (r.ok && Object.keys(r.value ?? {}).length > 0) store.setState({ prices: r.value });
      else asked = false;
    });
  }, []);
  return useStore(store, (s) => s.prices);
}

const dollars = (n: number): string => `$${n.toLocaleString(undefined, { minimumFractionDigits: Number.isInteger(n) ? 0 : 2, maximumFractionDigits: 3 })}`;

/** "$1 in, $5 out", or nothing when the price isn't known. */
export function priceOf(prices: Prices, provider: string, model: string): string | undefined {
  const price = prices[provider]?.[model];
  if (price === undefined) return undefined;
  const s = t().settings.model;
  return price[0] === 0 && price[1] === 0 ? s.free : s.price(dollars(price[0]), dollars(price[1]));
}

/** The same for `openrouter/openai/gpt-6.1-terra`. */
export function priceOfId(prices: Prices, id: string): string | undefined {
  const cut = id.indexOf('/');
  return cut === -1 ? undefined : priceOf(prices, id.slice(0, cut), id.slice(cut + 1));
}
