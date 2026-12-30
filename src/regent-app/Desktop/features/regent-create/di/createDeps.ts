// The one place the Create page's pieces are joined: the deacon client, the
// stored bindings and the platform answer, handed to its viewmodels. The app
// has no DI container, so this is a small factory, made when the route is
// first entered and kept.
import { type CreateClient, createClient } from '@/features/regent-create/data/createClient';
import { isWindows } from '@/shared/infrastructure/platform';
import { type SessionBindings, sessionBindings } from '@/features/regent-create/data/sessionBinding';

export interface CreateDeps {
  readonly client: CreateClient;
  readonly bindings: SessionBindings;
  /** Whether the `regent-create` address takes its Windows form. */
  readonly windows: boolean;
}

let deps: CreateDeps | undefined;

export function createDeps(): CreateDeps {
  deps ??= { client: createClient(), bindings: sessionBindings, windows: isWindows() };
  return deps;
}
