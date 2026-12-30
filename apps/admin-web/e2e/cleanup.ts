// Takes away what a run made, so the chart stays small for the next one. An Account cannot be
// deleted: it moves to one parking Jabatan that every run shares.
import { admin, createDivision, createPosition, createRole, type Named } from "./api.ts";

const PARKING = "UAT parkir";

type Role = { id: string; position: Named & { is_system: boolean }; account_count: number };
type Division = {
  id: string;
  parent_id: string | null;
  name: string;
  is_system: boolean;
  roles: Role[];
};

async function chart(token: string): Promise<Division[]> {
  return (await admin("/admin/organization", undefined, "GET", token)).divisions;
}

async function parkingRole(token: string): Promise<string> {
  const divisions = await chart(token);
  const home = divisions.find((row) => row.name === PARKING);
  if (home?.roles[0]) return home.roles[0].id;
  const division = home ?? (await createDivision(PARKING, { token }));
  const { items } = await admin("/admin/positions", undefined, "GET", token);
  const position =
    (items as Named[]).find((row) => row.name === PARKING) ??
    (await createPosition(PARKING, token));
  return (await createRole(division, position, { token })).id;
}

/** Moves the Accounts of a Jabatan; `keep` leaves those that another run made. */
async function empty(
  role: string,
  target: string,
  token: string,
  keep?: (name: string) => boolean,
) {
  const ids: string[] = [];
  let cursor = "";
  do {
    const page = await admin(`/admin/accounts?role_id=${role}${cursor}`, undefined, "GET", token);
    for (const account of page.items) {
      if (!keep?.(account.name)) ids.push(account.id);
    }
    cursor = page.next_cursor ? `&cursor=${encodeURIComponent(page.next_cursor)}` : "";
  } while (cursor);
  for (const id of ids) {
    const { version } = await admin(`/admin/accounts/${id}`, undefined, "GET", token);
    const body = { role_id: target, reason: "UAT", version };
    await admin(`/admin/accounts/${id}/role`, body, "POST", token);
  }
}

export async function cleanUp(tag: string, token: string) {
  const target = await parkingRole(token);
  const all = await chart(token);
  const made = all.filter((division) => division.name.includes(tag));

  const system = all.flatMap((row) => row.roles).find((role) => role.position.is_system);
  if (system) await empty(system.id, target, token, (name) => !name.includes(tag));
  for (const role of made.flatMap((division) => division.roles)) {
    if (role.account_count > 0) await empty(role.id, target, token);
    await admin(`/admin/roles/${role.id}`, undefined, "DELETE", token);
  }

  // The sub-Divisions go first.
  let left = made;
  while (left.length > 0) {
    const leaves = left.filter((row) => !left.some((other) => other.parent_id === row.id));
    for (const row of leaves) await admin(`/admin/divisions/${row.id}`, undefined, "DELETE", token);
    left = left.filter((row) => !leaves.includes(row));
  }

  const { items } = await admin("/admin/positions", undefined, "GET", token);
  for (const position of items as Named[]) {
    if (position.name.includes(tag)) {
      await admin(`/admin/positions/${position.id}`, undefined, "DELETE", token);
    }
  }
}
