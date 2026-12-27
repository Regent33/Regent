/** The name of a profile or an agent is also its folder and its @name, so the
 *  engine keeps "aunt-emma". People read "Aunt Emma". */
export const personName = (id: string): string =>
  id
    .split(/[-_\s]+/)
    .filter((word) => word !== '')
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(' ');
