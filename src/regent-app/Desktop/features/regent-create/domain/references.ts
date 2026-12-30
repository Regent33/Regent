import { t } from '@/shared/i18n/t';

export const REFERENCE_TYPES = 'image/png,image/jpeg,image/webp,image/gif,video/mp4,video/webm,video/quicktime';
const MAX_BYTES = 20 * 1024 * 1024;

export function referenceError(files: readonly File[]): string | undefined {
  const s = t().create.references;
  if (files.length > 8) return s.tooMany;
  for (const file of files) {
    if (file.type ? !REFERENCE_TYPES.split(',').includes(file.type) : !/\.(png|jpe?g|webp|gif|mp4|webm|mov)$/i.test(file.name)) {
      return s.wrongKind;
    }
    if (!file.size || file.size > MAX_BYTES) return s.wrongSize(file.name);
  }
  return undefined;
}

export function referencePrompt(prompt: string, files: readonly File[]) {
  if (!files.length) return prompt;
  return prompt + '\n\nUse the attached images and videos as source material for the requested creation or edit. ' +
    'Inspect them first. Import any needed media as project assets with create_project. Keep the source files untouched.';
}
