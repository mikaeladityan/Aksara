// The guard of the UAT database helper (e2e/db.ts): it writes rows, so it takes a throwaway local
// database only. No message holds a part of the address.
const LOCAL = new Set(["localhost", "127.0.0.1", "[::1]"]);

/** The libpq variables of `address`. Throws for anything but a local `_uat_` database. */
export function uatDatabase(address: string | undefined) {
  const url = address ? URL.parse(address) : null;
  if (!url) throw new Error("DATABASE_URL is not set, or is no address");
  const name = decodeURIComponent(url.pathname.slice(1));
  if (!name.includes("_uat_")) throw new Error("DATABASE_URL names no _uat_ database");
  if (!LOCAL.has(url.hostname)) throw new Error("DATABASE_URL names another machine");
  if (url.search) throw new Error("DATABASE_URL must hold no query");
  return {
    PGHOST: url.hostname.replace(/[[\]]/g, ""),
    PGPORT: url.port || "5432",
    PGUSER: decodeURIComponent(url.username),
    PGPASSWORD: decodeURIComponent(url.password),
    PGDATABASE: name,
  };
}
