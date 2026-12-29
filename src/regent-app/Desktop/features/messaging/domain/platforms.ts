import { GATEWAY_PLATFORMS, type GatewayPlatform } from '../../../../../shared/contracts/gatewayPlatforms';
export { GATEWAY_PLATFORMS, type GatewayPlatform };

/** Check presence using masked rows only. */
export function gatewayFields<T extends { name: string; set: boolean; group: string }>(
  platform: GatewayPlatform, keys: readonly T[],
) {
  const byName = new Map(keys.filter((k) => k.group === 'messaging').map((k) => [k.name, k]));
  const names = [...platform.required, ...(platform.optional ?? [])];
  return {
    fields: names.flatMap((name) => {
      const field = byName.get(name);
      return field ? [field] : [];
    }),
    missing: platform.required.filter((name) => !byName.get(name)?.set),
  };
}
