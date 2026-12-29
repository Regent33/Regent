// The models the composer offers too, as `<provider>/<model>`: what a setting
// for one job takes. A bare id would leave open who serves it.
import { useEffect, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { modelFrom, modelName } from '@/shared/ui/displayModel';

export interface NamedModel {
  readonly value: string;
  readonly label: string;
  readonly detail?: string;
}

export const named = (id: string): NamedModel => ({ value: id, label: modelName(id), detail: modelFrom(id) });

export function useNamedModels(): readonly NamedModel[] {
  const [models, setModels] = useState<readonly NamedModel[]>([]);
  useEffect(() => {
    let alive = true;
    void deaconRequest<{ id: string }[]>('model.list', {}).then((r) => {
      if (!alive || !r.ok || !Array.isArray(r.value)) return;
      setModels(r.value.filter((m) => m.id.includes('/')).map((m) => named(m.id)));
    });
    return () => {
      alive = false;
    };
  }, []);
  return models;
}
