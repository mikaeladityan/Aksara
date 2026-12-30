// The UAT admin through the API: it makes synthetic accounts. No value of it goes to a log.
import { readFileSync } from "node:fs";

const API = process.env.E2E_API_URL ?? "http://127.0.0.1:3100";

/** BR23: the seeded account, from the file of the topic and never from the environment. */
export function readAdmin() {
  const topic = process.env.UAT_TOPIC ?? "";
  if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(topic)) throw new Error("UAT_TOPIC must be kebab-case");
  const file = new URL(`../../../.uat/${topic}/admin.env`, import.meta.url);
  const values = new Map(
    readFileSync(file, "utf8")
      .split("\n")
      .filter(Boolean)
      .map((line) => {
        const at = line.indexOf("=");
        return [line.slice(0, at), line.slice(at + 1)];
      }),
  );
  const read = (key: string) => {
    const value = values.get(key);
    if (!value) throw new Error(`admin.env has no ${key}`);
    return value;
  };
  return {
    email: read("UAT_ADMIN_EMAIL"),
    password: read("UAT_ADMIN_PASSWORD"),
    secret: read("UAT_ADMIN_TOTP_SECRET"),
  };
}

/** RFC 6238 with the settings of BR28. */
export async function totp(secret: string, offset = 0): Promise<string> {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
  const bits = [...secret.replace(/\s/g, "")]
    .map((char) => alphabet.indexOf(char).toString(2).padStart(5, "0"))
    .join("");
  const key = new Uint8Array((bits.match(/.{8}/g) ?? []).map((byte) => parseInt(byte, 2)));
  const message = new DataView(new ArrayBuffer(8));
  message.setUint32(4, Math.floor(Date.now() / 30_000) + offset);
  const imported = await crypto.subtle.importKey(
    "raw",
    key,
    { name: "HMAC", hash: "SHA-1" },
    false,
    ["sign"],
  );
  const hash = new DataView(await crypto.subtle.sign("HMAC", imported, message.buffer));
  const at = hash.getUint8(19) & 15;
  return String((hash.getUint32(at) & 0x7fffffff) % 1_000_000).padStart(6, "0");
}

/** Waits for the next step of 30 seconds: a code works once (BR28). */
export const nextStep = () =>
  new Promise((done) => setTimeout(done, 30_000 - (Date.now() % 30_000) + 500));

async function call(path: string, body?: object, token?: string, method = "POST") {
  const response = await fetch(`${API}${path}`, {
    method,
    headers: {
      "content-type": "application/json",
      ...(token ? { authorization: `Bearer ${token}` } : {}),
    },
    body: body && JSON.stringify(body),
  });
  const text = await response.text();
  const json = text ? JSON.parse(text) : {};
  return { ok: response.ok, status: response.status, json };
}

/** The data of a call that must work. The error names the status and the code, never a body. */
async function send(path: string, body?: object, token?: string, method = "POST") {
  const { ok, status, json } = await call(path, body, token, method);
  if (!ok) throw new Error(`${path} answered ${status} ${json.code ?? ""}`);
  return json;
}

async function signInWith(email: string, password: string, secret: string): Promise<string> {
  const { challenge_token } = await send("/admin/auth/login", { email, password });
  const verify = async () => call("/admin/auth/mfa", { challenge_token, code: await totp(secret) });
  let answer = await verify();
  if (answer.json.code === "invalid_code") {
    await nextStep();
    answer = await verify();
  }
  const token = answer.json.token;
  if (!answer.ok || !token) throw new Error(`the sign-in of a UAT account: ${answer.status}`);
  return token;
}

export function signInAdmin(): Promise<string> {
  const { email, password, secret } = readAdmin();
  return signInWith(email, password, secret);
}

const run = () => {
  const token = process.env.E2E_ADMIN_TOKEN;
  if (!token) throw new Error("the global setup did not run");
  return token;
};

/** A read or a change as the UAT admin. */
export const admin = (path: string, body?: object, method = body ? "POST" : "GET", token = run()) =>
  send(path, body, token, method);

/** The answer of a change that this account asks for, refused or not. */
export async function asAccount(
  account: { email: string; password: string; secret: string },
  path: string,
  body: object,
  method = "PUT",
) {
  const token = await signInWith(account.email, account.password, account.secret);
  return call(path, body, token, method);
}

export type Named = { id: string; name: string };
/** A Jabatan: its name reads "<Divisi> · <Posisi>". */
export type Role = Named & { division: Named; position: Named };

export async function createDivision(
  name: string,
  { parent, token = run() }: { parent?: Named; token?: string } = {},
): Promise<Named> {
  const made = await send("/admin/divisions", { name, parent_id: parent?.id ?? null }, token);
  return { id: String(made.id), name };
}

export async function createPosition(name: string, token = run()): Promise<Named> {
  const made = await send("/admin/positions", { name }, token);
  return { id: String(made.id), name };
}

export async function createRole(
  division: Named,
  position: Named,
  { keys = [] as string[], token = run() } = {},
): Promise<Role> {
  const made = await send(
    "/admin/roles",
    { division_id: division.id, position_id: position.id },
    token,
  );
  const id = String(made.id);
  if (keys.length > 0) {
    await send(
      `/admin/roles/${id}/permissions`,
      { permissions: keys, reason: "UAT", version: made.version },
      token,
      "PUT",
    );
  }
  return { id, name: `${division.name} · ${position.name}`, division, position };
}

/** What the global setup made once for the run. */
export type Seed = {
  /** The top Division of the run. */
  home: Named;
  /** The Posisi that the Jabatan of one test share: a Posisi list holds at most 100. */
  shared: Named;
  staff: Role;
  /** The system Jabatan. */
  system: Role;
  /** A Jabatan far down the list of the options. */
  lastRole: Role;
  /** Holds 25 Accounts: two pages of the list. */
  crowded: Role;
};

export const seed = (): Seed => {
  const value = process.env.E2E_SEED;
  if (!value) throw new Error("the global setup did not run");
  return JSON.parse(value);
};

/** Every name of a run holds its tag, so the teardown finds what the run made. */
export const unique = (label: string) =>
  `${label} ${process.env.E2E_TAG}-${crypto.randomUUID().slice(0, 6)}`;

/** A new Division of its own with a Jabatan of the shared Posisi. */
export async function newRole(label: string, keys: string[] = [], parent?: Named): Promise<Role> {
  const division = await createDivision(unique(label), { parent });
  return createRole(division, seed().shared, { keys });
}

export type Account = { id: string; email: string; password: string; name: string };

/** A new synthetic account with a temporary password and no MFA. */
export async function createAccount({
  role = seed().staff.id,
  name = "Budi Santoso",
  token = run(),
} = {}): Promise<Account> {
  const email = `uat-${Date.now()}-${Math.floor(Math.random() * 1e6)}@example.test`;
  const password = `sementara ${crypto.randomUUID()}`;
  const { id } = await send("/admin/accounts", { name, email, password, role_id: role }, token);
  return { id: String(id), email, password, name };
}

/** Another admin sets a temporary password. */
export async function resetPassword(account: Account): Promise<string> {
  const password = `sementara ${crypto.randomUUID()}`;
  await admin(`/admin/accounts/${account.id}/password-reset`, { password, reason: "UAT" });
  return password;
}

/** Another admin ends every session of the account. */
export async function revokeSessions(account: Account): Promise<void> {
  await admin(`/admin/accounts/${account.id}/sessions/revoke`, { reason: "UAT" });
}
