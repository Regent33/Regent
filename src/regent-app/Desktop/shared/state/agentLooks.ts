'use client';
// The picture of each profile and agent: the photo or character picked for it,
// kept by the engine (picture.list and picture.set), so the terminal and every
// window have the same one. The characters people drew themselves are a box of
// drawings on this computer (localStorage); a picture that wears one carries it.
import { useEffect } from 'react';
import { deaconRequest, deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { type Store, createStore, useStore } from '@/shared/state/store';
import { type Drawn, type Look, type Picture, isPhoto, parseDrawing, parseLook, parsePicture } from '@/shared/ui/shades/characters';
import type { Grid } from '@/shared/ui/shades/shades';

/** A profile is who you talk to (profile.*); an agent works on tasks (agents.*). */
export type Owner = 'profile' | 'agent';

const LOOKS = 'regent.agentLooks';
const DRAWINGS = 'regent.agentDrawings';

type ByKey<T> = Readonly<Record<string, T>>;
/** No prototype: a name like "__proto__" is just a name. */
const empty = <T>(): Record<string, T> => Object.create(null);
const keyOf = (owner: Owner, name: string) => `${owner}/${name}`;

/** Only what parses comes back; anything else is as if never saved. */
function load<T>(key: string, parse: (raw: unknown) => T | null): ByKey<T> {
  const out = empty<T>();
  try {
    const raw: unknown = JSON.parse(window.localStorage.getItem(key) ?? '{}');
    if (typeof raw !== 'object' || raw === null) return out;
    for (const [k, value] of Object.entries(raw)) {
      const v = parse(value);
      if (v !== null) out[k] = v;
    }
  } catch {
    // Unreadable storage: as if nothing was ever drawn.
  }
  return out;
}

function save(key: string, value: object): void {
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Storage full or blocked: the change holds until Regent restarts.
  }
}

interface State {
  /** By owner and name: `profile/default`, `agent/reviewer`. */
  readonly pictures: ByKey<Picture>;
  /** Looks an older App kept on this computer, by name alone, until they moved. */
  readonly old: ByKey<Look>;
  readonly drawings: ByKey<Grid>;
}

const browser = typeof window !== 'undefined';
const store: Store<State> = createStore<State>({
  pictures: empty(),
  old: browser ? load(LOOKS, parseLook) : empty(),
  drawings: browser ? load(DRAWINGS, parseDrawing) : empty(),
});

/** Own keys only: an agent called "toString" has nothing until it gets one. */
const own = <T>(map: ByKey<T>, key: string): T | undefined => (Object.hasOwn(map, key) ? map[key] : undefined);

/** What `picture.list` said, as the store holds it. */
export function readPictures(rows: unknown): Pick<State, 'pictures' | 'drawings'> {
  const pictures = empty<Picture>();
  const drawings = empty<Grid>();
  for (const row of Array.isArray(rows) ? rows : []) {
    const { owner, name, picture } = Object(row) as Record<string, unknown>;
    const kept = parsePicture(picture);
    if ((owner !== 'profile' && owner !== 'agent') || typeof name !== 'string' || kept === null) continue;
    pictures[keyOf(owner, name)] = kept.picture;
    if (kept.drawing !== undefined && !isPhoto(kept.picture)) drawings[kept.picture.shape] = kept.drawing;
  }
  return { pictures, drawings };
}

export async function loadPictures(): Promise<void> {
  const list = await deaconRequestRetry('picture.list');
  if (!list.ok) return;
  const read = readPictures(list.value);
  store.setState((s) => ({ pictures: read.pictures, drawings: { ...s.drawings, ...read.drawings } }));
  await moveOld();
}

/** An older App kept looks on this computer: the engine gets each one, once. */
let moving = false;
async function moveOld(): Promise<void> {
  const { old } = store.getState();
  if (moving || Object.keys(old).length === 0) return;
  moving = true;
  const left = empty<Look>();
  for (const [name, look] of Object.entries(old)) {
    for (const owner of ['agent', 'profile'] as const) {
      const key = keyOf(owner, name);
      if (key === 'profile/default' || own(store.getState().pictures, key) !== undefined) continue;
      const sent = await deaconRequest('picture.set', { owner, name, look: worn(look) });
      // -32602: there is nobody of that name. Anything else is tried again.
      const nobody = !sent.ok && Object(sent.error.cause).code === -32602;
      if (sent.ok) store.setState((s) => ({ pictures: { ...s.pictures, [key]: look } }));
      else if (!nobody) left[name] = look;
    }
  }
  store.setState({ old: left });
  save(LOOKS, left);
  moving = false;
}

let started = false;
function start(): void {
  if (started || !isTauri()) return;
  started = true;
  const refresh = () => void loadPictures();
  refresh();
  subscribe({ method: 'pictures.changed' }, refresh);
  subscribe({ method: 'agents.changed' }, refresh);
  // The terminal has an engine of its own, whose changes are not announced here.
  window.addEventListener('focus', refresh);
}

/** What was picked for it, or nothing: then its name gives it a character. */
export function usePicture(owner: Owner, name: string): Picture | undefined {
  useEffect(start, []);
  return useStore(store, (s) => own(s.pictures, keyOf(owner, name)) ?? own(s.old, name));
}

/** A look as the engine keeps it: with the drawing it wears, if it wears one. */
const worn = (look: Look) => {
  const drawing = own(store.getState().drawings, look.shape);
  return drawing === undefined ? look : { ...look, drawing };
};

/** Keeps a picture, or with null takes it away. Says what went wrong. */
export async function setPicture(owner: Owner, name: string, picture: Picture | null): Promise<string | undefined> {
  let given: Record<string, unknown> = { remove: true };
  if (picture !== null) given = isPhoto(picture) ? { photo: picture.photo.slice(picture.photo.indexOf(',') + 1) } : { look: worn(picture) };
  const kept = await deaconRequest('picture.set', { owner, name, ...given });
  if (!kept.ok) return kept.error.message;
  await loadPictures();
  return undefined;
}

/** Everybody who wears a drawing gets `next`: the look again, or none. */
async function change(id: Drawn, next: (look: Look) => Look | null): Promise<void> {
  for (const [key, picture] of Object.entries(store.getState().pictures)) {
    if (isPhoto(picture) || picture.shape !== id) continue;
    const at = key.indexOf('/');
    await setPicture(key.slice(0, at) as Owner, key.slice(at + 1), next(picture));
  }
}

/** Keeps a drawing (new, or over the one with this id) and returns its shape. */
export function saveDrawing(grid: Grid, id: Drawn = `drawn:${Date.now().toString(36)}`): Drawn {
  store.setState((s) => ({ drawings: { ...s.drawings, [id]: grid } }));
  save(DRAWINGS, store.getState().drawings);
  void change(id, (look) => look);
  return id;
}

/** Forgets a drawing; whoever wears it goes back to their name's own look. */
export async function deleteDrawing(id: Drawn): Promise<void> {
  await change(id, () => null);
  store.setState((s) => {
    const { [id]: _gone, ...drawings } = s.drawings;
    return { drawings };
  });
  save(DRAWINGS, store.getState().drawings);
}

export function useDrawing(id: string): Grid | undefined {
  return useStore(store, (s) => own(s.drawings, id));
}

export function useDrawings(): ByKey<Grid> {
  return useStore(store, (s) => s.drawings);
}
