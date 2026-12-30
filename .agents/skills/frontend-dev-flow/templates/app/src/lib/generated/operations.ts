// Stands for the generated map of packages/api-client (`rbac` skill). Never write it by hand in the product.
const RULES = {
  "GET /admin/divisions": "admin_org:read",
  "POST /admin/divisions": "admin_org:write",
  "PATCH /admin/divisions/{id}": "admin_org:write",
} as const;

export type Operation = keyof typeof RULES;
export type Actor = { id: string; name: string; permissions: string[] };

/** UX only: hides an action. The server checks again. */
export const can = (actor: Actor | null, operation: Operation) =>
  actor?.permissions.includes(RULES[operation]) ?? false;
