export type LiveModel = {
  id: string;
  label: string;
  provider: string;
  key_var: string;
  workspace: boolean;
  /** Free and without a key: `workspace` holds its address on this computer. */
  local?: boolean;
  input_hz: number;
  output_hz: number;
  keys: { slot: number; masked?: string }[];
};

export type LiveStatus = {
  model: string;
  slot: number;
  workspace?: string | null;
  invalid: boolean;
  ready: boolean;
  models: LiveModel[];
};

export function liveKeyRows<T extends { name: string }>(entries: readonly T[]): T[] {
  const names = new Set<string>();
  return entries.filter(({ name }) => {
    if (!/^(?:OPENAI|GEMINI|DASHSCOPE)_API_KEY(?:_[2-8])?$/.test(name) || names.has(name)) return false;
    names.add(name);
    return true;
  });
}
