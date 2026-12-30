// Clipboard writes that survive the Tauri webview: on Windows the app origin
// (http://tauri.localhost) is not a secure context, so `navigator.clipboard`
// can be undefined and the async API throws before copying. Try it first,
// then fall back to the classic hidden-textarea + execCommand path.
/** A clipboard that waits for an answer nobody sees must not hold up the other way. */
const soon = <T,>(work: Promise<T>): Promise<T> =>
  Promise.race([work, new Promise<never>((_, no) => setTimeout(() => no(new Error('no answer')), 800))]);

export async function copyText(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard !== undefined) {
      await soon(navigator.clipboard.writeText(text));
      return true;
    }
  } catch {
    // fall through to the legacy path
  }
  const area = document.createElement('textarea');
  area.value = text;
  area.setAttribute('readonly', '');
  area.style.position = 'fixed';
  area.style.opacity = '0';
  document.body.appendChild(area);
  area.select();
  let ok = false;
  try {
    ok = document.execCommand('copy');
  } catch {
    ok = false;
  }
  area.remove();
  return ok;
}

/** What is on the clipboard, as a paste brings it: words, or a picture as a file. */
export async function readClipboard(): Promise<DataTransfer | undefined> {
  const data = new DataTransfer();
  try {
    for (const item of await navigator.clipboard.read()) {
      const picture = item.types.find((type) => type.startsWith('image/'));
      if (item.types.includes('text/plain')) data.setData('text/plain', await (await item.getType('text/plain')).text());
      else if (picture !== undefined) data.items.add(new File([await item.getType(picture)], `image.${picture.slice(6)}`, { type: picture }));
    }
    return data;
  } catch {
    // An older webview reads words only, and says so by refusing the rest.
  }
  try {
    data.setData('text/plain', await navigator.clipboard.readText());
    return data;
  } catch {
    return undefined;
  }
}
