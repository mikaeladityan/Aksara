// The draft of the permission dialog. A key is `<module>:<action>`; the registry names the modules.
// UX only: the API checks every key (OR6).
import { PERMISSION_MODULES, PERMISSIONS } from "./permission-labels.ts";
import { holds } from "./permissions.ts";

type Actor = Parameters<typeof holds>[0];
type Group = { module: string; keys: readonly string[] };
export type Level = "none" | "read" | "full";

const readOf = (key: string) => `${key.slice(0, key.indexOf(":"))}:read`;
/** The read key that a key needs, or nothing when the key is a read key. */
const neededBy = (key: string) => (readOf(key) === key ? undefined : readOf(key));

export const canChange = (actor: Actor, key: string) => holds(actor, key);

const same = (a: readonly string[], b: readonly string[]) =>
  a.length === b.length && a.every((key) => b.includes(key));

const keysAt = ({ module, keys }: Group, level: Level) => {
  if (level === "full") return [...keys];
  return level === "read" ? [`${module}:read`] : [];
};

export function levelOf(group: Group, draft: readonly string[]): Level | "custom" {
  const held = group.keys.filter((key) => draft.includes(key));
  return (
    (["none", "read", "full"] as const).find((level) => same(held, keysAt(group, level))) ??
    "custom"
  );
}

export function applyLevel(group: Group, level: Level, draft: readonly string[]): string[] {
  return [...draft.filter((key) => !group.keys.includes(key)), ...keysAt(group, level)];
}

/** False when the level adds or removes a key that the actor lacks. */
export function levelAllowed(actor: Actor, group: Group, level: Level, draft: readonly string[]) {
  const { added, removed } = diff(draft, applyLevel(group, level, draft));
  return [...added, ...removed].every((key) => canChange(actor, key));
}

export function diff(stored: readonly string[], draft: readonly string[]) {
  return {
    added: draft.filter((key) => !stored.includes(key)),
    removed: stored.filter((key) => !draft.includes(key)),
  };
}

/**
 * One checkbox. A key adds its read key and reports it in `added`. Removing a read key that others
 * need changes nothing until `confirmed`; `dependents` names them.
 */
export function toggle(draft: readonly string[], key: string, checked: boolean, confirmed = false) {
  if (checked) {
    const read = neededBy(key);
    const added = read && !draft.includes(read) ? [read] : [];
    const next = [...added, key].filter((item) => !draft.includes(item));
    return { draft: [...draft, ...next], added, dependents: [] as string[] };
  }
  const dependents = draft.filter((item) => neededBy(item) === key);
  if (dependents.length > 0 && !confirmed) return { draft: [...draft], added: [], dependents };
  return {
    draft: draft.filter((item) => item !== key && !dependents.includes(item)),
    added: [],
    dependents: [] as string[],
  };
}

/** "Salin dari Jabatan": the source becomes the draft. A key that the actor lacks stays as stored. */
export function copyFrom(source: readonly string[], stored: readonly string[], actor: Actor) {
  const kept = [...source, ...stored].filter(
    (key, index, all) =>
      all.indexOf(key) === index &&
      !canChange(actor, key) &&
      source.includes(key) !== stored.includes(key),
  );
  const mixed = [
    ...source.filter((key) => canChange(actor, key)),
    ...stored.filter((key) => !canChange(actor, key)),
  ];
  // A kept key keeps its read key, which the source may not have.
  const reads = mixed.map(neededBy).filter((read) => read !== undefined);
  return { draft: [...new Set([...mixed, ...reads])], kept };
}

const text = (entry: object | undefined) => Object.values(entry ?? {}).join(" ");

/** The modules and keys that match, by the names and lines of the dialog. */
export function searchModules<T extends Group>(groups: readonly T[], search: string): T[] {
  const needle = search.trim().toLocaleLowerCase("id");
  if (!needle) return [...groups];
  const matches = (value: string) => value.toLocaleLowerCase("id").includes(needle);
  const modules: Record<string, object> = PERMISSION_MODULES;
  const permissions: Record<string, object> = PERMISSIONS;
  return groups.flatMap((group) => {
    const { [group.module]: module } = modules;
    if (matches(text(module))) return [group];
    const keys = group.keys.filter((key) => matches(text(permissions[key])));
    return keys.length ? [{ ...group, keys }] : [];
  });
}

/** False when a press on the card would add or remove a key that the actor lacks. */
export function cardAllowed(actor: Actor, draft: readonly string[], key: string) {
  const { draft: next } = toggle(draft, key, !draft.includes(key), true);
  const { added, removed } = diff(draft, next);
  return [...added, ...removed].every((item) => canChange(actor, item));
}

type ModuleText = { label: string; line: string; group: string };

/** The texts of the dialog. A module or key without a text shows its id, so nothing disappears. */
export function moduleText(module: string): ModuleText {
  const known: Record<string, ModuleText | undefined> = PERMISSION_MODULES;
  return known[module] ?? { label: module, line: "", group: "Lainnya" };
}

export function permissionText(key: string): { name: string; line: string } {
  const known: Record<string, { name: string; line: string } | undefined> = PERMISSIONS;
  return known[key] ?? { name: key, line: "" };
}

const chip = (key: string, added: boolean) => {
  const module = moduleText(key.slice(0, key.indexOf(":"))).label;
  return { key, added, text: `${module}: ${permissionText(key).name}` };
};

/** One chip per change for the footer. */
export function changeChips(stored: readonly string[], draft: readonly string[]) {
  const { added, removed } = diff(stored, draft);
  return [...added.map((key) => chip(key, true)), ...removed.map((key) => chip(key, false))];
}
