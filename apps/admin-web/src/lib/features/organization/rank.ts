// The draft order of the Positions. The first is rank 1.

/** `ids` with `id` moved one place up (-1) or down (+1). The ends do not move. */
export function move(ids: readonly string[], id: string, step: -1 | 1): string[] {
  const next = [...ids];
  const from = next.indexOf(id);
  const to = from + step;
  const other = next[to];
  if (from < 0 || other === undefined) return next;
  next[to] = id;
  next[from] = other;
  return next;
}

export const changed = (stored: readonly string[], draft: readonly string[]) =>
  stored.length !== draft.length || stored.some((id, index) => draft[index] !== id);

type Ranked = { id: string; version: number };

/** `rows` with the row of `id` moved one place. The rows keep their data. */
export function moveRow<T extends Ranked>(rows: readonly T[], id: string, step: -1 | 1): T[] {
  const order = move(
    rows.map((row) => row.id),
    id,
    step,
  );
  return order.flatMap((next) => rows.filter((row) => row.id === next));
}

const stamps = (rows: readonly Ranked[]) =>
  rows.map(({ id, version }) => `${id}:${version}`).sort();

/**
 * `dirty`: the draft has another order. `behind`: the rows changed elsewhere after the draft began,
 * so a save would be refused (OR7).
 */
export function orderState(stored: readonly Ranked[], draft: readonly Ranked[] | undefined) {
  const dirty =
    draft !== undefined &&
    changed(
      stored.map(({ id }) => id),
      draft.map(({ id }) => id),
    );
  const behind = dirty && stamps(stored).join() !== stamps(draft ?? []).join();
  return { dirty, behind };
}
