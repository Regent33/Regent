import { placeCandidates } from '@/features/butler/domain/placeWords';

/** A resolved place: its map coordinates plus Nominatim's full display name
 * (the marker label shows the name; the coords place it). */
export interface GeoHit {
  readonly lon: number;
  readonly lat: number;
  readonly label: string;
  /** Nominatim's boundingbox as [south, north, west, east] degrees — how BIG
   * the place is. Drives the globe's landing altitude and the street map's
   * fit (a country fits its outline; a landmark sinks to building scale). */
  readonly bbox?: readonly [number, number, number, number];
  /** What it is: "city", "country", "park"… (Nominatim's own word). */
  readonly kind?: string;
}

/** Where people live. Their borders reach far past what is meant by the name:
 * Manila's cover its bay, Tokyo's an island 1,000 km out. */
const SETTLEMENTS = new Set([
  'city', 'town', 'village', 'hamlet', 'municipality', 'borough', 'city_district', 'suburb', 'quarter',
  'neighbourhood', 'neighborhood',
]);
const SETTLEMENT_ZOOM = 13;
const PUSH_IN = 2;

/** The street view's camera: where it lands, and the wider view it opens on.
 * It always moves IN. It used to open at one fixed zoom and then fit the
 * border, so for any big city it pulled away from the place just shown. */
export function streetZoom(fit: number, kind?: string): { from: number; to: number } {
  const to = kind !== undefined && SETTLEMENTS.has(kind) ? Math.max(fit, SETTLEMENT_ZOOM) : fit;
  return { from: Math.max(1, to - PUSH_IN), to };
}

/** A sane [south, north, west, east] box, or null — guards against a stray
 * degenerate Nominatim result (NaN, or south>=north/west>=east) that would
 * hand a downstream map a box it silently renders NOTHING for. */
export function validBbox(
  bbox: GeoHit['bbox'],
): readonly [number, number, number, number] | null {
  if (bbox === undefined) return null;
  const [s, n, w, e] = bbox;
  return Number.isFinite(s) && Number.isFinite(n) && Number.isFinite(w) && Number.isFinite(e) && s < n && w < e
    ? bbox
    : null;
}

// Memoize by normalized query — the same place is looked up by the viewmodel
// (to gate the globe) and again by MapBackdrop (to draw it); one network call
// serves both, and repeats are instant. Only real answers (a hit, or a genuine
// empty result) are cached — a network error isn't, so it can retry.
const cache = new Map<string, GeoHit | null>();

// Nominatim scores every hit 0–1 by real-world significance (population,
// notability). The location CUES below are loose enough to fire on ordinary
// conversation ("where's the bug", "the flight to Denver was late") — and
// nearly any word happens to name SOME obscure hamlet/stream on Earth. A
// floor of 0.2 (small-town-and-up) keeps genuine "where is Manila / the
// Eiffel Tower / Yellowstone" asks working while dropping the trivial-word
// matches that were popping the map during normal chat. A name of several
// words is no such accident: Rizal Park scores 0.08 and still has to open.
const MIN_IMPORTANCE = 0.2;
const MIN_IMPORTANCE_NAMED = 0.05;

// Place → coordinates + label via Nominatim (CSP-allowed). Null on miss/offline.
export async function geocodePlace(query: string): Promise<GeoHit | null> {
  const key = query.trim().toLowerCase();
  if (key === '') return null;
  const cached = cache.get(key);
  if (cached !== undefined) return cached;
  try {
    const res = await fetch(
      `https://nominatim.openstreetmap.org/search?format=json&limit=3&extratags=1&q=${encodeURIComponent(query.trim())}`,
    );
    const hits = (await res.json()) as Array<{
      lat?: string;
      lon?: string;
      display_name?: string;
      boundingbox?: string[];
      importance?: number;
      addresstype?: string;
      extratags?: { linked_place?: string } | null;
    }>;
    const least = /\s/.test(query.trim()) ? MIN_IMPORTANCE_NAMED : MIN_IMPORTANCE;
    const known = hits.filter((h) => (h.importance ?? 1) >= least);
    // "Rizal Park, Manila": the hit in Manila itself, before one that only has
    // the word somewhere in its address (Las Piñas, "Metro Manila").
    const [, within] = key.split(/\s*,\s*/);
    const inside = (h: (typeof hits)[number]) => (h.display_name ?? '').toLowerCase().split(', ').includes(within);
    const hit = known.find(inside) ?? known[0];
    // Tokyo is a "province" by its border and a city by its place.
    const kind = hit?.extratags?.linked_place ?? hit?.addresstype;
    // Nominatim's boundingbox arrives as ["latmin","latmax","lonmin","lonmax"].
    const bb =
      hit?.boundingbox?.length === 4 ? hit.boundingbox.map(Number) : undefined;
    const bbox =
      bb !== undefined && bb.every(Number.isFinite)
        ? ([bb[0], bb[1], bb[2], bb[3]] as const)
        : undefined;
    const result: GeoHit | null =
      hit?.lat !== undefined && hit.lon !== undefined
        ? {
            lon: Number(hit.lon),
            lat: Number(hit.lat),
            label: hit.display_name ?? query.trim(),
            ...(bbox ? { bbox } : {}),
            ...(kind ? { kind } : {}),
          }
        : null;
    cache.set(key, result);
    return result;
  } catch {
    return null; // offline / blocked — don't cache, allow retry
  }
}

/** Geocode-gate: return the candidate queries that resolve to a real place.
 * `max` caps pins; `maxAttempts` caps network calls so a chatty reply full of
 * proper nouns can't spam Nominatim. Empty ⇒ open nothing. */
export async function resolvePlaces(
  text: string,
  followUp = false,
  max = 3,
  maxAttempts = 6,
): Promise<string[]> {
  const resolved: string[] = [];
  for (const candidate of placeCandidates(text, followUp).slice(0, maxAttempts)) {
    if (resolved.length >= max) break;
    const hit = await geocodePlace(candidate); // cached; sequential respects the rate limit
    if (hit) resolved.push(candidate);
  }
  return resolved;
}
