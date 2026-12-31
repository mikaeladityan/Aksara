// The one way the run changes rows: time cases, and a fresh start for the fixed Google identities.
// Each statement is fixed, psql quotes each value, and no value reaches the output.
import { spawnSync } from "node:child_process";
import { uatDatabase } from "../src/lib/testing/uat-database.ts";

const BY_EMAIL = "(SELECT id FROM portal_accounts WHERE email = :'email')";
const HASH = "sha256(convert_to(:'email', 'UTF8'))";

const STATEMENTS = {
  check: "SELECT 1;",
  countAccounts: "SELECT count(*) FROM portal_accounts WHERE email = lower(:'email');",
  /** A new run finds no trace of an address. Sessions go with the account. */
  forget: `
    BEGIN;
    DELETE FROM portal_identities WHERE account_id IN ${BY_EMAIL};
    DELETE FROM portal_password_resets WHERE account_id IN ${BY_EMAIL};
    DELETE FROM portal_accounts WHERE email = :'email';
    DELETE FROM portal_registrations WHERE email = :'email';
    DELETE FROM portal_mail_requests WHERE email_hash = ${HASH};
    COMMIT;`,
  ageRegistration: `
    UPDATE portal_registrations
       SET requested_at = requested_at - :'age'::interval, expires_at = expires_at - :'age'::interval
     WHERE email = :'email';`,
  ageReset: `
    UPDATE portal_password_resets
       SET requested_at = requested_at - :'age'::interval, expires_at = expires_at - :'age'::interval
     WHERE account_id IN ${BY_EMAIL};`,
  ageMailSlot: `
    UPDATE portal_mail_requests
       SET last_sent_at = last_sent_at - :'age'::interval
     WHERE email_hash = ${HASH};`,
  ageSessions: `
    UPDATE portal_sessions
       SET created_at = created_at - :'age'::interval, last_seen_at = last_seen_at - :'age'::interval,
           expires_at = expires_at - :'age'::interval
     WHERE account_id IN ${BY_EMAIL};`,
  tenantId: "SELECT id FROM tenants WHERE name = :'name';",
  /** A member without an invitation. A Pemilik takes a free seat (BR2). */
  addMember: `
    INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
    SELECT :'tenant'::uuid, gen_random_uuid(), a.id, string_to_array(:'roles', ','),
           CASE WHEN 'owner' = ANY (string_to_array(:'roles', ',')) THEN
             (SELECT min(n) FROM generate_series(1, 3) n
               WHERE NOT EXISTS (SELECT 1 FROM portal_members m WHERE m.account_id = a.id AND m.owner_slot = n))
           END
      FROM portal_accounts a WHERE a.email = :'email';`,
  /** Members without a password, for a list of more than one page. */
  seedMembers: `
    WITH accounts AS (
      INSERT INTO portal_accounts (id, email, name)
      SELECT gen_random_uuid(), 'uat-seed-' || substr(md5(gen_random_uuid()::text), 1, 16) || '@example.test',
             'Anggota Uji ' || lpad(n::text, 2, '0')
        FROM generate_series(1, :'count'::int) n
      RETURNING id
    )
    INSERT INTO portal_members (tenant_id, id, account_id, roles)
    SELECT :'tenant'::uuid, gen_random_uuid(), id, ARRAY['operator'] FROM accounts;`,
  countMembers: `
    SELECT count(*) FROM portal_members m JOIN portal_accounts a ON a.id = m.account_id
     WHERE m.tenant_id = :'tenant'::uuid AND a.email = :'email';`,
  ageInvitation: `
    UPDATE portal_invitations SET expires_at = expires_at - :'age'::interval WHERE email = :'email';`,
  ageClosed: `
    UPDATE tenants SET closed_at = closed_at - :'age'::interval WHERE id = :'tenant'::uuid;`,
  /** Invitation mails of the last 24 hours (BR8). */
  seedSends: `
    INSERT INTO portal_invitation_sends (tenant_id, id)
    SELECT :'tenant'::uuid, gen_random_uuid() FROM generate_series(1, :'count'::int);`,
};

function run(name: keyof typeof STATEMENTS, values: Record<string, string> = {}): string {
  const variables = Object.entries(values).flatMap(([key, value]) => ["-v", `${key}=${value}`]);
  const result = spawnSync(
    "psql",
    ["-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1", ...variables],
    {
      input: STATEMENTS[name],
      // Only these: an inherited PGHOSTADDR or PGSERVICE would move the connection.
      env: { PATH: process.env.PATH ?? "", ...uatDatabase(process.env.DATABASE_URL) },
      encoding: "utf8",
    },
  );
  // The output of psql can quote a value.
  if (result.status !== 0) throw new Error(`the database statement "${name}" failed`);
  return result.stdout.trim();
}

export const checkDatabase = () => void run("check");
export const countAccounts = (email: string) => Number(run("countAccounts", { email }));
export const forget = (email: string) => void run("forget", { email });
export const ageRegistration = (email: string, age: string) =>
  void run("ageRegistration", { email, age });
export const ageReset = (email: string, age: string) => void run("ageReset", { email, age });
/** BR27: a second mail of one kind waits 60 seconds. */
export const ageMailSlot = (email: string) => void run("ageMailSlot", { email, age: "61 seconds" });
export const ageSessions = (email: string, age: string) => void run("ageSessions", { email, age });

export function tenantId(name: string): string {
  const id = run("tenantId", { name });
  if (!id) throw new Error("no Lembaga of that name");
  return id;
}
export const addMember = (tenant: string, email: string, roles: string) =>
  void run("addMember", { tenant, email, roles });
export const seedMembers = (tenant: string, count: number) =>
  void run("seedMembers", { tenant, count: String(count) });
export const countMembers = (tenant: string, email: string) =>
  Number(run("countMembers", { tenant, email }));
export const ageInvitation = (email: string, age: string) =>
  void run("ageInvitation", { email, age });
export const ageClosed = (tenant: string, age: string) => void run("ageClosed", { tenant, age });
export const seedSends = (tenant: string, count: number) =>
  void run("seedSends", { tenant, count: String(count) });
