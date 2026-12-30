// What the chart and its sheets compute from the loaded rows.
import { toQuery } from "@aksara/web-core/bff";
import { PERMISSION_MODULES } from "./permission-labels.ts";

export const ZOOM = { min: 50, max: 100, step: 10 } as const;

export const stepZoom = (zoom: number, direction: 1 | -1) =>
  Math.min(ZOOM.max, Math.max(ZOOM.min, zoom + direction * ZOOM.step));

/** The URL of the screen: a tab, or one open sheet. Without the leading slash, for `resolve`. */
export function chartUrl({
  tab,
  division,
  role,
}: {
  tab?: string;
  division?: string;
  role?: string;
}) {
  const query = toQuery(
    role ? { role } : division ? { division } : { tab: tab === "positions" ? tab : undefined },
  ).toString();
  return query ? `organization?${query}` : "organization";
}

/** The Division of an open sheet. Nothing when the record is gone. */
export function divisionSheetId(
  divisions: readonly { id: string; roles: readonly { id: string }[] }[],
  kind: "division" | "role",
  id: string,
) {
  return divisions.find((division) =>
    kind === "division" ? division.id === id : division.roles.some((role) => role.id === id),
  )?.id;
}

export const treeRows = <T extends { status: string }>(rows: readonly T[]) =>
  rows.filter((row) => row.status === "active");

/** The Posisi that the Division may still take a Jabatan from. */
export function positionChoices(
  positions: readonly { id: string; name: string; is_system: boolean }[],
  division: { roles: readonly { position: { id: string } }[] },
  text: string,
) {
  const used = new Set(division.roles.map((role) => role.position.id));
  const needle = text.trim().toLocaleLowerCase("id");
  return positions
    .filter((position) => !position.is_system && !used.has(position.id))
    .filter((position) => position.name.toLocaleLowerCase("id").includes(needle))
    .map(({ id, name }) => ({ id, label: name }));
}

/** One count per module that the Jabatan holds a key of. */
export function moduleAccess(
  groups: readonly { module: string; keys: readonly string[] }[],
  held: readonly string[],
) {
  const labels: Record<string, { label: string }> = PERMISSION_MODULES;
  return groups.flatMap(({ module, keys }) => {
    const count = keys.filter((key) => held.includes(key)).length;
    if (count === 0) return [];
    return [{ module, label: labels[module]?.label ?? module, count, total: keys.length }];
  });
}
