// For the tests: an Office file as the XML of its parts, without the ZIP.
import { type Link, type Parts, inside } from './parts';
import { parseXml } from './xml';

/** `links`: per part, `id: type target`. */
export const fakeParts = (files: Record<string, string>, links: Record<string, Record<string, string>> = {}): Parts => ({
  xml: async (path) => (files[path] === undefined ? undefined : { root: parseXml(files[path]), cut: false }),
  links: async (path) =>
    Object.fromEntries(
      Object.entries(links[path] ?? {}).map(([id, said]): [string, Link] => {
        const [type, target] = said.split(' ') as [string, string];
        const outside = /^\w+:/.test(target);
        return [id, { type, target: outside ? target : inside(path, target), outside }];
      }),
    ),
  picture: (path) => (/\.(png|jpe?g)$/.test(path) ? `blob:${path}` : undefined),
});
