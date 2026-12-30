import {
  admin,
  createAccount,
  createDivision,
  createPosition,
  createRole,
  type Role,
  type Seed,
  signInAdmin,
} from "./api.ts";
import { cleanUp } from "./cleanup.ts";

/** Runs `make` for 0 to count - 1, at most 5 at a time. */
async function batch<T>(count: number, make: (index: number) => Promise<T>): Promise<T[]> {
  const made: T[] = [];
  for (let from = 0; from < count; from += 5) {
    const size = Math.min(5, count - from);
    made.push(...(await Promise.all(Array.from({ length: size }, (_, i) => make(from + i)))));
  }
  return made;
}

async function systemRole(token: string): Promise<Role> {
  const { divisions } = await admin("/admin/organization", undefined, "GET", token);
  for (const division of divisions) {
    for (const role of division.roles) {
      if (!role.position.is_system) continue;
      const { id, name } = role.position;
      return {
        id: role.id,
        name: `${division.name} · ${name}`,
        division: { id: division.id, name: division.name },
        position: { id, name },
      };
    }
  }
  throw new Error("the chart has no system Jabatan");
}

/** One sign-in of the UAT admin for the whole run. The workers inherit the variables. */
export default async function globalSetup() {
  const token = await signInAdmin();
  process.env.E2E_ADMIN_TOKEN = token;
  // "zz" sorts after every other name, so these Jabatan are far behind the first options.
  const tag = `zz${Date.now().toString(36)}`;
  process.env.E2E_TAG = tag;
  const number = (index: number) => String(index + 1).padStart(3, "0");

  const home = await createDivision(`UAT ${tag}`, { token });
  const staff = await createRole(home, await createPosition(`Staf ${tag}`, token), { token });
  const crowded = await createRole(home, await createPosition(`Ramai ${tag}`, token), { token });
  const shared = await createPosition(`Uji ${tag}`, token);
  // 60 Jabatan in the one Division, for the search of the combobox.
  const many = await batch(58, async (i) =>
    createRole(home, await createPosition(`Jabatan ${tag} ${number(i)}`, token), { token }),
  );
  await batch(25, (i) =>
    createAccount({ role: crowded.id, name: `Anggota ${tag} ${number(i)}`, token }),
  );

  process.env.E2E_SEED = JSON.stringify({
    home,
    shared,
    staff,
    crowded,
    system: await systemRole(token),
    lastRole: many[57]!,
  } satisfies Seed);

  return () => cleanUp(tag, token);
}
