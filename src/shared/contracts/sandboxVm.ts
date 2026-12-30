// Regent's Windows VM setup protocol. The engine checks these pins again
// when it receives confirmation. Never accept pins from the selected folder.
export interface BootFile {
  readonly name: string;
  readonly bytes: number;
  readonly sha256: string;
}

export interface VmSetup {
  readonly installed: boolean;
  readonly files: readonly BootFile[];
}

export function validVmSetup(value: unknown): value is VmSetup {
  const setup = value as Partial<VmSetup> | null;
  return typeof setup?.installed === "boolean" && Array.isArray(setup.files)
    && setup.files.length === 2
    && setup.files.every((file, i) => file?.name === ["kernel", "initrd.img"][i]
      && Number.isSafeInteger(file.bytes) && file.bytes > 0
      && typeof file.sha256 === "string" && /^[a-f0-9]{64}$/.test(file.sha256));
}
