// The Divisions of the chart answer as a tree. The rows come flat, with `parent_id`.

type Row = { id: string; parent_id?: string | null; name: string };
export type TreeNode<T> = T & { children: TreeNode<T>[] };

const byName = (a: Row, b: Row) => a.name.localeCompare(b.name, "id");

/** Roots and children by name. A row whose parent is not in the list is a root. */
export function buildTree<T extends Row>(rows: readonly T[]): TreeNode<T>[] {
  const nodes = new Map<string, TreeNode<T>>(rows.map((row) => [row.id, { ...row, children: [] }]));
  const roots: TreeNode<T>[] = [];
  for (const node of [...nodes.values()].sort(byName)) {
    const parent = node.parent_id ? nodes.get(node.parent_id) : undefined;
    (parent?.children ?? roots).push(node);
  }
  return roots;
}

/** The names from the top Division down to `id`. */
export function pathOf(rows: readonly Row[], id: string): string[] {
  const byId = new Map(rows.map((row) => [row.id, row]));
  const names: string[] = [];
  for (let row = byId.get(id); row; row = row.parent_id ? byId.get(row.parent_id) : undefined) {
    names.unshift(row.name);
  }
  return names;
}

export function descendantIds(rows: readonly Row[], id: string): Set<string> {
  const found = new Set<string>();
  const pending = [id];
  for (let parent = pending.pop(); parent !== undefined; parent = pending.pop()) {
    for (const row of rows) {
      if (row.parent_id !== parent) continue;
      found.add(row.id);
      pending.push(row.id);
    }
  }
  return found;
}

/** The Divisions that `id` may move below, by path. Without `id` (a new one): every shown Division. */
export function parentChoices<T extends Row & { status: string }>(
  rows: readonly T[],
  id?: string,
): T[] {
  const excluded = id ? descendantIds(rows, id).add(id) : new Set<string>();
  const path = (row: T) => pathOf(rows, row.id).join(" / ");
  return rows
    .filter((row) => row.status === "active" && !excluded.has(row.id))
    .sort((a, b) => path(a).localeCompare(path(b), "id"));
}

type Searchable = { id: string; name: string; roles: { id: string; position: { name: string } }[] };

/**
 * The matches of a search and every parent of a match. `roleIds` are the Roles of the Accounts that
 * the API found. Returns nothing when there is nothing to search for.
 */
export function searchTree(tree: TreeNode<Searchable>[], text: string, roleIds: readonly string[]) {
  const needle = text.trim().toLocaleLowerCase("id");
  if (!needle && roleIds.length === 0) return undefined;
  const matches = (name: string) => needle !== "" && name.toLocaleLowerCase("id").includes(needle);
  const accounts = new Set(roleIds);
  const visible = new Set<string>();
  const divisions = new Set<string>();
  const roles = new Set<string>();

  function walk(node: TreeNode<Searchable>): boolean {
    const found = node.roles.filter((role) => accounts.has(role.id) || matches(role.position.name));
    for (const role of found) roles.add(role.id);
    if (matches(node.name)) divisions.add(node.id);
    // Every child is walked, so that each of its matches is collected.
    const below = node.children.map(walk).includes(true);
    const shown = below || found.length > 0 || divisions.has(node.id);
    if (shown) visible.add(node.id);
    return shown;
  }
  tree.forEach(walk);
  return { visible, divisions, roles };
}

/** A Division counts its own Jabatan and Accounts, not those of its sub-Divisions. */
export function countsOf({ roles }: { roles: { account_count: number }[] }) {
  return {
    roles: roles.length,
    accounts: roles.reduce((sum, role) => sum + role.account_count, 0),
  };
}

export function foldableIds<T>(tree: TreeNode<T & { id: string }>[]): string[] {
  return tree.flatMap((node) =>
    node.children.length ? [node.id, ...foldableIds(node.children)] : [],
  );
}
