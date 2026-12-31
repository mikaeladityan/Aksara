#!/usr/bin/env bun
// Checks the migrations against the database rules. It reads every *.up.sql in order and judges the
// final state, so a later migration can repair an older one. Run: bun scripts/check-migrations.ts
//   D01  an up file without its down file
//   D02  a foreign key without an index; a concurrent index inside a transaction
//   D07  a missing primary key or created_at; a type that loses data
//   D11  no delete strategy in the header; CASCADE without a reason (`-- CASCADE <table>: <reason>`)
//   D13  a constraint without a name, a TEXT column without a CHECK, a foreign key without ON DELETE
//   D15  DROP, RENAME, SET NOT NULL, or a type change without a `-- D15: <why the old release works>` line
//   D16  a table with tenant_id without forced row level security and a policy
//   D17  a change of an existing table without SET LOCAL lock_timeout
//   S09  tenant_id that may be NULL, or a unique index that does not start with it (ADR 0022: one seat key may)
//   S17  no grant for the runtime role (also through PUBLIC), UPDATE on a whole table, TRUNCATE, a change of roles,
//        an open SECURITY DEFINER function
// A text parser can miss a form of SQL. For S17 and D16 the authority is the catalog test
// apps/core-api/tests/it/schema_security.rs; this script tells the author earlier.
// It cannot judge normalization, or whether an index serves a real query: that is the review.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

export interface Problem {
  file: string;
  rule: string;
  message: string;
}

interface Policy {
  restrictive: boolean;
  tenant: boolean;
  forSelect: boolean;
  own: boolean;
}
interface ForeignKey {
  columns: string[];
  onDelete: string | null;
}
interface Table {
  file: string;
  columns: Map<string, { type: string; notNull: boolean }>;
  primaryKey: string[];
  /** Column lists of every index, unique constraint, and the primary key. */
  indexes: string[][];
  uniques: { columns: string[]; partial: boolean }[];
  foreignKeys: ForeignKey[];
  checks: string[];
  unnamed: number;
  strategy: boolean;
  granted: boolean;
  wholeUpdate: boolean;
  truncate: boolean;
  rls: boolean;
  forced: boolean;
  /** Policy name -> what it is: restrictive, the Tenant condition, a read of own rows (ADR 0022). */
  policies: Map<string, Policy>;
}

const ROLE = "aksara_app";
/** Applied before D17 existed. A merged migration never changes (D01). */
const BEFORE_D17 = "20261230110003";
const LOSSY = /^(varchar|character varying|char|character|timestamp(?! ?with time zone)|timestamp without time zone|float\d?|real|double precision|money|serial|bigserial|smallserial)\b/;
const RISKY = /\bDROP\s+(?:TABLE|COLUMN|TYPE)\b|\bRENAME\s+(?:COLUMN|TO)\b|\bSET\s+NOT\s+NULL\b|\bALTER\s+COLUMN\s+\w+\s+(?:SET\s+DATA\s+)?TYPE\b/i;

/** The only condition that a permissive policy may have (ADR 0019). */
const TENANT_CONDITION = "tenant_id = (select nullif(current_setting('app.tenant_id', true), '')::uuid)";
/** ADR 0022: the two tables with a read policy for own rows, and the one condition of each. */
const OWN_ROW_CONDITIONS = new Map([
  ["portal_members", "account_id = (select nullif(current_setting('app.account_id', true), '')::uuid)"],
  ["portal_invitations", "email = (select nullif(current_setting('app.account_email', true), ''))"],
]);
/** ADR 0022: the one unique key that does not start with tenant_id. It limits an account across Lembaga.
 *  With a predicate it would limit some rows only, so it must have none. */
const SEAT_KEY = { table: "portal_members", columns: "account_id,owner_slot" };
const oneLine = (text: string) => text.toLowerCase().replace(/\s+/g, " ").trim();

/** The conditions of a policy: every USING and WITH CHECK. */
const conditionsOf = (statement: string) =>
  [...statement.matchAll(/\b(?:USING|WITH\s+CHECK)\s*(?=\()/gi)].map((m) => oneLine(inParens(statement, m.index)));

/** A Tenant policy holds at least one condition, and each one is the Tenant condition. */
function isTenantPolicy(statement: string): boolean {
  const conditions = conditionsOf(statement);
  return conditions.length > 0 && conditions.every((c) => c === TENANT_CONDITION);
}

/** A read of own rows: FOR SELECT, on an allowed table, with its one USING condition. */
function isOwnRowPolicy(table: string, forSelect: boolean, statement: string): boolean {
  const conditions = conditionsOf(statement);
  return forSelect && !/\bWITH\s+CHECK\b/i.test(statement) && conditions.length === 1 && conditions[0] === OWN_ROW_CONDITIONS.get(table);
}

/** Blanks comments, and optionally the content of strings. Dollar-quoted bodies stay: they hold the grants. */
function strip(sql: string, strings: boolean): string {
  return sql.replace(/--[^\n]*|\/\*[\s\S]*?\*\/|'(?:[^']|'')*'/g, (hit) => {
    if (hit.startsWith("'")) return strings ? "''" : hit;
    return hit.replace(/[^\n]/g, " ");
  });
}

/** Splits at `separator` outside parentheses, strings, and dollar quotes. */
function split(text: string, separator: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  let quoted = false;
  let dollar = false;
  for (let i = 0; i < text.length; i += 1) {
    if (!quoted && text.startsWith("$$", i)) {
      dollar = !dollar;
      i += 1;
      continue;
    }
    const ch = text[i];
    if (dollar) continue;
    if (ch === "'") quoted = !quoted;
    if (quoted) continue;
    if (ch === "(") depth += 1;
    else if (ch === ")") depth -= 1;
    else if (ch === separator && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p) => p.trim()).filter((p) => p !== "");
}

/** The text between the first "(" at or after `from` and its partner. */
function inParens(text: string, from = 0): string {
  const open = text.indexOf("(", from);
  if (open === -1) return "";
  let depth = 0;
  for (let i = open; i < text.length; i += 1) {
    if (text[i] === "(") depth += 1;
    else if (text[i] === ")" && --depth === 0) return text.slice(open + 1, i);
  }
  return "";
}

/** Column names of an index or key list. An expression such as lower(name) gives the names inside it. */
const names = (list: string): string[] =>
  split(list, ",").map((part) => (part.includes("(") ? inParens(part) : part).trim().split(/\s+/)[0]?.toLowerCase() ?? "");
const bare = (name: string) => name.replace(/^public\./i, "").replace(/"/g, "").toLowerCase();
const onDelete = (text: string) => text.match(/\bON\s+DELETE\s+(CASCADE|RESTRICT|SET\s+NULL|SET\s+DEFAULT|NO\s+ACTION)/i)?.[1]?.toUpperCase() ?? null;

function addConstraint(table: Table, text: string): void {
  const named = /^CONSTRAINT\s+/i.test(text);
  const body = text.replace(/^CONSTRAINT\s+\S+\s+/i, "");
  if (/^PRIMARY\s+KEY/i.test(body)) {
    table.primaryKey = names(inParens(body));
    table.indexes.push(table.primaryKey);
    return;
  }
  if (!named) table.unnamed += 1;
  if (/^UNIQUE/i.test(body)) {
    table.uniques.push({ columns: names(inParens(body)), partial: false });
    table.indexes.push(names(inParens(body)));
  } else if (/^CHECK/i.test(body)) table.checks.push(inParens(body).toLowerCase());
  else if (/^FOREIGN\s+KEY/i.test(body)) table.foreignKeys.push({ columns: names(inParens(body)), onDelete: onDelete(body) });
}

const CONSTRAINT = /^(CONSTRAINT|PRIMARY\s+KEY|UNIQUE|CHECK|FOREIGN\s+KEY|EXCLUDE)\b/i;

function addColumn(table: Table, text: string): void {
  const [, rawName = "", rest = ""] = text.match(/^(\S+)\s+([\s\S]*)$/) ?? [];
  const name = bare(rawName);
  const type = rest.toLowerCase().split(/\s+(?=not\b|null\b|default\b|primary\b|unique\b|check\b|references\b|constraint\b|collate\b|generated\b)/)[0]?.trim() ?? "";
  const primary = /\bPRIMARY\s+KEY\b/i.test(rest);
  table.columns.set(name, { type, notNull: primary || /\bNOT\s+NULL\b/i.test(rest) });
  if (primary) {
    table.primaryKey = [name];
    table.indexes.push([name]);
  }
  const named = /\bCONSTRAINT\s+\S+\s+(?:CHECK|UNIQUE|REFERENCES)/i.test(rest);
  if (/\bUNIQUE\b/i.test(rest)) {
    table.uniques.push({ columns: [name], partial: false });
    table.indexes.push([name]);
    if (!named) table.unnamed += 1;
  }
  const check = rest.search(/\bCHECK\s*\(/i);
  if (check !== -1) {
    table.checks.push(inParens(rest, check).toLowerCase());
    if (!named) table.unnamed += 1;
  }
  if (/\bREFERENCES\b/i.test(rest)) {
    table.foreignKeys.push({ columns: [name], onDelete: onDelete(rest) });
    if (!named) table.unnamed += 1;
  }
}

export function checkMigrations(dir: string): Problem[] {
  const problems: Problem[] = [];
  const tables = new Map<string, Table>();
  const cascadeReasons = new Set<string>();
  const files = readdirSync(dir).filter((f) => f.endsWith(".up.sql")).sort();

  for (const file of files) {
    const add = (rule: string, message: string) => problems.push({ file, rule, message });
    const raw = readFileSync(join(dir, file), "utf8");
    const sql = strip(raw, false);
    const code = strip(raw, true);
    const created = new Set<string>();
    if (!existsSync(join(dir, file.replace(".up.sql", ".down.sql")))) add("D01", "no down file");
    for (const [, table = ""] of raw.matchAll(/--\s*CASCADE\s+(\w+):\s*\S/g)) cascadeReasons.add(table.toLowerCase());
    if (RISKY.test(code) && !/--\s*D15:\s*\S/.test(raw)) {
      add("D15", "drops, renames, or tightens something without a '-- D15: <why the running release still works>' line");
    }

    let touchesExisting = false;
    let concurrent = false;
    for (const statement of split(sql, ";")) {
      const make = statement.match(/^CREATE\s+(?:UNLOGGED\s+)?TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?([\w."]+)/i);
      if (make) {
        const name = bare(make[1] ?? "");
        const table: Table = {
          file, columns: new Map(), primaryKey: [], indexes: [], uniques: [], foreignKeys: [], checks: [], unnamed: 0,
          strategy: /delete strategy/i.test(raw), granted: false, wholeUpdate: false, truncate: false, rls: false, forced: false, policies: new Map(),
        };
        for (const part of split(inParens(statement), ",")) {
          if (CONSTRAINT.test(part)) addConstraint(table, part);
          else addColumn(table, part);
        }
        tables.set(name, table);
        created.add(name);
        continue;
      }
      const index = statement.match(/^CREATE\s+(UNIQUE\s+)?INDEX\s+(CONCURRENTLY\s+)?[\s\S]*?\bON\s+(?:ONLY\s+)?([\w."]+)/i);
      if (index) {
        const name = bare(index[3] ?? "");
        const columns = names(inParens(statement, index[0].length));
        // A partial index serves a foreign key only for some rows. The exception holds every row with a value:
        // "column = value" never matches NULL, also in the lookup of ON DELETE SET NULL.
        const predicate = statement.match(/\bWHERE\b([\s\S]*)$/i)?.[1];
        if (predicate === undefined) tables.get(name)?.indexes.push(columns);
        else if (oneLine(predicate) === `${columns[0]} is not null`) tables.get(name)?.indexes.push(columns.slice(0, 1));
        if (index[1]) tables.get(name)?.uniques.push({ columns, partial: predicate !== undefined });
        if (index[2]) concurrent = true;
        else if (!created.has(name)) touchesExisting = true;
        continue;
      }
      const alter = statement.match(/^ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:ONLY\s+)?([\w."]+)\s+([\s\S]*)$/i);
      if (alter) {
        const name = bare(alter[1] ?? "");
        const table = tables.get(name);
        if (!created.has(name)) touchesExisting = true;
        if (!table) continue;
        for (const action of split(alter[2] ?? "", ",")) {
          const constraint = action.match(/^ADD\s+((?:CONSTRAINT|PRIMARY|UNIQUE|CHECK|FOREIGN)\b[\s\S]*)$/i);
          const column = action.match(/^ADD\s+(?:COLUMN\s+)?(?:IF\s+NOT\s+EXISTS\s+)?(\w[\s\S]*)$/i);
          const change = action.match(/^ALTER\s+COLUMN\s+(\w+)\s+(SET|DROP)\s+NOT\s+NULL/i);
          if (constraint) addConstraint(table, constraint[1] ?? "");
          else if (column) addColumn(table, column[1] ?? "");
          else if (change) {
            const target = table.columns.get(bare(change[1] ?? ""));
            if (target) target.notNull = change[2]?.toUpperCase() === "SET";
          } else if (/^RENAME\s+CONSTRAINT/i.test(action)) table.unnamed = Math.max(0, table.unnamed - 1);
          else if (/^(ENABLE|DISABLE)\s+ROW\s+LEVEL/i.test(action)) table.rls = /^ENABLE/i.test(action);
          else if (/^(NO\s+)?FORCE\s+ROW\s+LEVEL/i.test(action)) table.forced = /^FORCE/i.test(action);
          const dropped = action.match(/^DROP\s+COLUMN\s+(?:IF\s+EXISTS\s+)?(\w+)/i);
          if (dropped) table.columns.delete(bare(dropped[1] ?? ""));
        }
        continue;
      }
      const policy = statement.match(/^(CREATE|ALTER|DROP)\s+POLICY\s+(?:IF\s+EXISTS\s+)?([\w"]+)\s+ON\s+([\w."]+)/i);
      if (policy) {
        const table = bare(policy[3] ?? "");
        const policies = tables.get(table)?.policies;
        const name = bare(policy[2] ?? "");
        const verb = policy[1]?.toUpperCase();
        if (verb === "DROP") policies?.delete(name);
        else if (verb === "CREATE") {
          const forSelect = /\bFOR\s+SELECT\b/i.test(statement);
          policies?.set(name, {
            restrictive: /\bAS\s+RESTRICTIVE\b/i.test(statement),
            tenant: isTenantPolicy(statement),
            forSelect,
            own: isOwnRowPolicy(table, forSelect, statement),
          });
        } else {
          const old = policies?.get(name);
          if (old) policies?.set(name, { ...old, tenant: isTenantPolicy(statement), own: isOwnRowPolicy(table, old.forSelect, statement) });
        }
      }
      const drop = statement.match(/^DROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?([\w."]+)/i);
      if (drop) tables.delete(bare(drop[1] ?? ""));
    }

    // Grants sit in DO blocks, so read them from the whole text, in order.
    for (const [, verb, rightsText = "", objectText = "", rolesText = ""] of code.matchAll(
      /\b(GRANT|REVOKE)\s+(?:GRANT\s+OPTION\s+FOR\s+)?([^;]*?)\s+ON\s+([^;]*?)\s+(?:TO|FROM)\s+([^;]*)/gi,
    )) {
      const roles = rolesText.replace(/\b(WITH\s+GRANT\s+OPTION|CASCADE|RESTRICT|GRANTED\s+BY[\s\S]*)\b/gi, "").split(",").map((r) => bare(r.trim()));
      // Every role is a member of PUBLIC.
      const give = verb?.toUpperCase() === "GRANT";
      if (!roles.includes(ROLE) && !(give && roles.includes("public"))) continue;
      if (/^(FUNCTION|PROCEDURE|ROUTINE|SCHEMA|TYPE|DOMAIN|SEQUENCE|DATABASE|LANGUAGE)\b/i.test(objectText)) continue;
      const rights = split(rightsText, ",").map((r) => r.toUpperCase());
      const all = rights.some((r) => /^ALL\b/.test(r));
      const everyTable = /^ALL\s+TABLES\b/i.test(objectText);
      const targets = everyTable ? [...tables.keys()] : objectText.replace(/^TABLES?\s+/i, "").split(",").map((n) => bare(n.trim()));
      for (const name of targets) {
        const table = tables.get(name);
        if (!table) {
          if (give) add("S17", `GRANT on ${name}: this checker does not know that table`);
          continue;
        }
        if (give) table.granted = true;
        if (all || rights.includes("UPDATE")) table.wholeUpdate = give;
        if (all || rights.includes("TRUNCATE")) table.truncate = give;
      }
    }
    if (/\bALTER\s+DEFAULT\s+PRIVILEGES\b/i.test(code)) add("S17", "ALTER DEFAULT PRIVILEGES hides the grants of later tables; grant per table");
    if (/\bGRANT\s+\w+(?:\s*,\s*\w+)*\s+TO\b/i.test(code)) add("S17", "GRANT of a role to a role: the runtime role is a member of nothing");
    if (/\b(?:ALTER|CREATE)\s+(?:ROLE|USER)\b/i.test(code)) add("S17", "creates or changes a role; roles belong to the server setup");
    for (const m of sql.matchAll(/\bCREATE\s+(?:OR\s+REPLACE\s+)?FUNCTION\s+([\w."]+)\s*\([^)]*\)([\s\S]*?)AS\s+\$\$/gi)) {
      if (!/\bSECURITY\s+DEFINER\b/i.test(m[2] ?? "")) continue;
      const name = bare(m[1] ?? "");
      if (!/\bSET\s+search_path\b/i.test(m[2] ?? "")) add("S17", `${name}(): SECURITY DEFINER without SET search_path`);
      if (!new RegExp(`REVOKE\\s+(?:EXECUTE|ALL)\\s+ON\\s+FUNCTION\\s+${name}\\b[^;]*FROM\\s+PUBLIC`, "i").test(code)) {
        add("S17", `${name}(): SECURITY DEFINER without REVOKE EXECUTE ... FROM PUBLIC`);
      }
    }

    if (concurrent && !/^--\s*no-transaction/.test(raw)) add("D02", "CREATE INDEX CONCURRENTLY needs '-- no-transaction' as the first line");
    if (touchesExisting && (file.split("_")[0] ?? "") > BEFORE_D17 && !/\bSET\s+LOCAL\s+lock_timeout\b/i.test(code)) {
      add("D17", "changes an existing table without SET LOCAL lock_timeout");
    }
  }

  for (const [name, table] of tables) {
    const add = (rule: string, message: string) => problems.push({ file: table.file, rule, message: `${name}${message}` });
    if (!table.strategy) add("D11", ": no 'Delete strategy:' in the header comment");
    if (table.primaryKey.length === 0) add("D07", ": no primary key");
    const isLink = [...table.columns.keys()].every((c) => table.primaryKey.includes(c));
    if (!isLink && !table.columns.has("created_at")) add("D07", ": no created_at");
    for (const [column, { type }] of table.columns) {
      if (LOSSY.test(type)) add("D07", `.${column}: type ${type} (rules/data.md → D07)`);
      if (type === "text" && !table.checks.some((c) => new RegExp(`\\b${column}\\b`).test(c))) add("D13", `.${column}: TEXT without a CHECK that names it`);
    }
    if (table.unnamed > 0) add("D13", `: ${table.unnamed} constraint(s) without a name`);
    for (const { columns, onDelete: action } of table.foreignKeys) {
      const key = ` (${columns.join(", ")})`;
      if (!table.indexes.some((index) => columns.every((c) => index.slice(0, columns.length).includes(c)))) {
        add("D02", `${key}: foreign key without an index that starts with it`);
      }
      if (!action) add("D13", `${key}: foreign key without ON DELETE`);
      if (action === "CASCADE" && !cascadeReasons.has(name)) add("D11", `${key}: CASCADE without a line '-- CASCADE ${name}: <reason>'`);
    }
    if (!table.granted) add("S17", `: no GRANT for ${ROLE}`);
    if (table.wholeUpdate) add("S17", ": GRANT UPDATE on the whole table; name the columns");
    if (table.truncate) add("S17", ": GRANT TRUNCATE");
    const tenant = table.columns.get("tenant_id");
    if (tenant && !NO_RLS.has(name)) {
      if (!tenant.notNull) add("S09", ".tenant_id: may be NULL");
      for (const { columns, partial } of table.uniques) {
        const seat = name === SEAT_KEY.table && columns.join(",") === SEAT_KEY.columns && !partial;
        if (columns[0] !== "tenant_id" && !seat) add("S09", `: unique (${columns.join(", ")}) does not start with tenant_id`);
      }
      if (!table.rls || !table.forced) add("D16", ": row level security is not enabled and forced");
      const policies = [...table.policies];
      if (!policies.some(([, p]) => p.tenant && !p.restrictive)) add("D16", ": no policy on app.tenant_id");
      for (const [policy, p] of policies) if (!p.restrictive && !p.tenant && !p.own) add("D16", `: policy ${policy} allows more than the Tenant condition`);
    }
  }
  return problems.sort((a, b) => a.file.localeCompare(b.file));
}

/** Tables that hold rows of the platform and of Tenants. The reason stands in their migration. */
const NO_RLS = new Set(["audit_logs"]);

if (import.meta.main) {
  const problems = checkMigrations(join(import.meta.dir, "../apps/core-api/migrations"));
  for (const p of problems) console.error(`${p.rule} ${p.file}: ${p.message}`);
  if (problems.length > 0) {
    console.error(`check-migrations: ${problems.length} problem(s)`);
    process.exit(1);
  }
  console.log("check-migrations: ok");
}
