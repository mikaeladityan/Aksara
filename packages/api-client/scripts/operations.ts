// Writes src/operations.ts from openapi.json: the gate of every operation (H08, FS12, ADR 0017).
import { join } from "node:path";

const METHODS = new Set(["get", "post", "put", "patch", "delete"]);
const KEYLESS = new Set(["authenticated", "public"]);

type Document = {
  paths: Record<string, Record<string, unknown>>;
  components: { schemas: Record<string, { enum?: string[] }> };
};

/** Throws when an operation has no gate, two gates, or one that the contract does not list. */
export function operationsSource(document: Document): string {
  const permissions = new Set(document.components.schemas.Permission?.enum);
  const references = new Set(document.components.schemas.Reference?.enum);
  const rules = Object.entries(document.paths).flatMap(([path, item]) =>
    Object.entries(item)
      .filter(([method]) => METHODS.has(method))
      .map(([method, value]) => {
        const name = `${method.toUpperCase()} ${path}`;
        const operation = value as { "x-permission"?: string; "x-reference"?: string };
        const permission = operation["x-permission"];
        const reference = operation["x-reference"];
        if ((permission === undefined) === (reference === undefined))
          throw new Error(`${name}: needs one gate`);
        if (reference !== undefined) {
          if (!references.has(reference))
            throw new Error(`${name}: unknown reference ${reference}`);
          return [name, `reference:${reference}`] as const;
        }
        if (!KEYLESS.has(permission!) && !permissions.has(permission!)) {
          throw new Error(`${name}: unknown permission ${permission}`);
        }
        return [name, permission!] as const;
      }),
  );
  const rows = rules
    .toSorted(([a], [b]) => (a < b ? -1 : 1))
    .map(([name, rule]) => `  ${JSON.stringify(name)}: ${JSON.stringify(rule)},\n`)
    .join("");
  return `// Generated from openapi.json by scripts/operations.ts. Never edit it (FD01).
const RULES = {
${rows}} as const;

export type Operation = keyof typeof RULES;

/** The part of \`GET /admin/me\` that opens operations. */
export type Grants = { readonly permissions: readonly string[]; readonly references: readonly string[] };

/** True when the caller may run the operation. In a page it is UX only: the API checks again (FS01). */
export function can(actor: Grants | null, operation: Operation): boolean {
  const rule: string | undefined = RULES[operation];
  if (rule === undefined) throw new Error("unknown operation");
  if (rule === "public") return true;
  if (!actor) return false;
  if (rule === "authenticated") return true;
  if (rule.startsWith("reference:")) return actor.references.includes(rule.slice("reference:".length));
  return actor.permissions.includes(rule);
}
`;
}

if (import.meta.main) {
  const root = join(import.meta.dir, "..");
  const document = (await Bun.file(
    join(root, "../../apps/core-api/openapi.json"),
  ).json()) as Document;
  await Bun.write(join(root, "src/operations.ts"), operationsSource(document));
}
