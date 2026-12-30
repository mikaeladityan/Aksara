/** A person grants only what they hold. A Super Admin holds every key. */
export const holds = (
  // The session actor lists every key of a system Role, so the flag is optional.
  actor: { permissions: readonly string[]; all_permissions?: boolean },
  key: string,
) => actor.all_permissions === true || actor.permissions.includes(key);
