import type { Entry } from './index';
export interface Delta {
  changed: Entry[];
  removed: string[];
  reset?: boolean;
}
export function mergeWindows(prev: Entry[], delta: Delta): Entry[] {
  const byId = new Map((delta.reset ? [] : prev).map((item) => [item.id, item]));
  for (const id of delta.removed) byId.delete(id);
  for (const item of delta.changed)
    byId.set(item.id, { ...item, icon: item.icon ?? byId.get(item.id)?.icon ?? null });
  return [...byId.values()];
}
