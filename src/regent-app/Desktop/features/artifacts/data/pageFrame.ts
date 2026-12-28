// A web page to look at and nothing more. It is drawn in a frame that may do
// nothing (`sandbox=""`), without its scripts, under a rule that lets it load
// only what lies beside it. Links lead nowhere: this is a picture of a page.
import { fileUrl, readStart } from './artifactFile';

const STYLE_LIMIT = 1024 * 1024;
/** Things that act, load or lead away. `link` goes too: a hint like `preconnect` is not covered by the rule. */
const GONE = 'script, noscript, base, meta[http-equiv], link, iframe, frame, object, embed, portal, template';

/** The words of the page as `srcDoc` takes them. */
export async function pageFrame(rel: string, html: string): Promise<string> {
  const page = new DOMParser().parseFromString(html, 'text/html');
  const folder = rel.slice(0, rel.lastIndexOf('/') + 1);
  for (const link of page.querySelectorAll('link[rel~="stylesheet"]')) {
    const file = (link.getAttribute('href') ?? '')
      .replace(/^\.\//, '')
      .replace(/[?#].*$/, '')
      .replace(/%20/g, ' ');
    if (file === '' || /^([a-z][a-z\d+.-]*:|\/)/i.test(file)) continue;
    const read = await readStart(`${folder}${file}`, STYLE_LIMIT).catch(() => undefined);
    if (read === undefined) continue;
    const style = page.createElement('style');
    style.textContent = new TextDecoder().decode(read.bytes).replace(/<\/style/gi, '');
    link.replaceWith(style);
  }
  for (const gone of page.querySelectorAll(GONE)) gone.remove();
  // Inside a drawing `href` also names its own parts, which stay.
  for (const link of page.querySelectorAll('a, area')) for (const name of ['href', 'xlink:href']) link.removeAttribute(name);
  const own = fileUrl('');
  const rule = page.createElement('meta');
  rule.httpEquiv = 'Content-Security-Policy';
  rule.content = `default-src 'none'; style-src 'unsafe-inline'; img-src ${own} data: blob:; media-src ${own} data:; font-src data:; base-uri ${own}`;
  const base = page.createElement('base');
  base.href = fileUrl(folder);
  page.head.prepend(rule, base);
  return `<!doctype html>${page.documentElement.outerHTML}`;
}
