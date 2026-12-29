// A web page to look at and nothing more. It is drawn in a frame that may do
// nothing (`sandbox=""`), without its scripts, under a rule that lets it load
// only what lies beside it. Links lead nowhere: this is a picture of a page.
import { fileUrl, readStart } from './artifactFile';

const STYLE_LIMIT = 1024 * 1024;
/** Things that act, load or lead away. `link` goes too: a hint like `preconnect` is not covered by the rule. */
const GONE = 'script, noscript, base, meta[http-equiv], link, iframe, frame, object, embed, portal, template';

/** Cleaned words can read as something else the next time (`<math>` and an
 * unclosed `<style>` do it), and the frame reads them once more. */
const ROUNDS = 6;

/** The words of the page as `srcDoc` takes them, or nothing when they never
 * stay the same: then its source is what can be shown. */
export async function pageFrame(rel: string, html: string): Promise<string | undefined> {
  const folder = rel.slice(0, rel.lastIndexOf('/') + 1);
  const styled = new DOMParser().parseFromString(html, 'text/html');
  await inlineStyles(styled, folder);
  let words = styled.documentElement.outerHTML;
  for (let round = 0; round < ROUNDS; round++) {
    const page = new DOMParser().parseFromString(words, 'text/html');
    const found = page.querySelectorAll(GONE);
    for (const gone of found) gone.remove();
    // Inside a drawing `href` also names its own parts, which stay.
    for (const link of page.querySelectorAll('a, area')) for (const name of ['href', 'xlink:href']) link.removeAttribute(name);
    page.head.prepend(...rules(page, folder));
    const next = `<!doctype html>${page.documentElement.outerHTML}`;
    // Nothing changed, and all there was to take out were the two of ours.
    if (next === words && found.length === 2) return words;
    words = next;
  }
  return undefined;
}

async function inlineStyles(page: Document, folder: string): Promise<void> {
  for (const link of page.querySelectorAll('link[rel~="stylesheet"]')) {
    const file = (link.getAttribute('href') ?? '')
      .replace(/^\.\//, '')
      .replace(/[?#].*$/, '')
      .replace(/%20/g, ' ');
    if (file === '' || /^([a-z][a-z\d+.-]*:|\/)/i.test(file)) continue;
    const read = await readStart(`${folder}${file}`, STYLE_LIMIT).catch(() => undefined);
    if (read === undefined) continue;
    const style = page.createElement('style');
    // `<\/style` means the same in CSS and doesn't end the element.
    style.textContent = new TextDecoder().decode(read.bytes).replace(/<\/(?=style)/gi, '<\\/');
    link.replaceWith(style);
  }
}

function rules(page: Document, folder: string): readonly Element[] {
  const own = fileUrl('');
  const rule = page.createElement('meta');
  rule.httpEquiv = 'Content-Security-Policy';
  rule.content = `default-src 'none'; style-src 'unsafe-inline'; img-src ${own} data: blob:; media-src ${own} data:; font-src data:; base-uri ${own}`;
  const base = page.createElement('base');
  base.href = fileUrl(folder);
  return [rule, base];
}
