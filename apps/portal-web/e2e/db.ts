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
