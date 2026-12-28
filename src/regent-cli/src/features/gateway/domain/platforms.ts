import {
  GATEWAY_PLATFORMS,
  type GatewayPlatform,
} from "../../../../../shared/contracts/gatewayPlatforms.ts";

export { GATEWAY_PLATFORMS, type GatewayPlatform };

export function gatewayPlatform(name: string): GatewayPlatform | undefined {
  return GATEWAY_PLATFORMS.find((p) => p.id === name.toLowerCase());
}

export function validGatewayField(key: string, value: string): boolean {
  if (key === "DISCORD_PUBLIC_KEY") return /^[a-f0-9]{64}$/i.test(value);
  if (key.endsWith("_URL")) {
    const url = URL.parse(value);
    return (
      !!url &&
      url.protocol === "https:" &&
      !url.username &&
      !url.password &&
      !/[?#\\\s]/.test(value)
    );
  }
  return value.trim() !== "";
}
