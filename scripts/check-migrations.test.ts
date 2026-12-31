import { afterAll, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { checkMigrations } from "./check-migrations";

const scratch = mkdtempSync(join(tmpdir(), "check-migrations-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

/** A table that follows every rule. A test changes one part of it. */
const GOOD = `-- Delete strategy: never.
CREATE TABLE parents (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT parents_name_ck CHECK (char_length(name) BETWEEN 1 AND 100)
);
DO $$ BEGIN
    GRANT SELECT, INSERT ON parents TO aksara_app;
    GRANT UPDATE (name) ON parents TO aksara_app;
END $$;`;
const CHILD = `-- Delete strategy: hard.
CREATE TABLE children (
    id UUID PRIMARY KEY,
    parent_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT children_parent_fk FOREIGN KEY (parent_id) REFERENCES parents (id) ON DELETE RESTRICT
);
CREATE INDEX children_parent_idx ON children (parent_id);
DO $$ BEGIN GRANT SELECT, INSERT, DELETE ON children TO aksara_app; END $$;`;
const TENANT = `-- Delete strategy: never.
CREATE TABLE exams (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    code TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT exams_code_ck CHECK (char_length(code) <= 20)
);
CREATE UNIQUE INDEX exams_code_uq ON exams (tenant_id, code);
ALTER TABLE exams ENABLE ROW LEVEL SECURITY;
ALTER TABLE exams FORCE ROW LEVEL SECURITY;
CREATE POLICY exams_tenant ON exams USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
DO $$ BEGIN GRANT SELECT, INSERT ON exams TO aksara_app; END $$;`;

/** The two tables of ADR 0022: a Tenant policy and a read policy for own rows. */
const MEMBERS = `-- Delete strategy: hard.
CREATE TABLE portal_members (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    owner_slot SMALLINT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_members_slot_uq UNIQUE (account_id, owner_slot)
);
ALTER TABLE portal_members ENABLE ROW LEVEL SECURITY;
ALTER TABLE portal_members FORCE ROW LEVEL SECURITY;
CREATE POLICY portal_members_tenant ON portal_members USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY portal_members_own ON portal_members FOR SELECT USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid));
DO $$ BEGIN GRANT SELECT, INSERT ON portal_members TO aksara_app; END $$;`;
const INVITATIONS = `-- Delete strategy: hard.
CREATE TABLE portal_invitations (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    email TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_invitations_email_ck CHECK (char_length(email) <= 254)
);
ALTER TABLE portal_invitations ENABLE ROW LEVEL SECURITY;
ALTER TABLE portal_invitations FORCE ROW LEVEL SECURITY;
CREATE POLICY portal_invitations_tenant ON portal_invitations USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY portal_invitations_own ON portal_invitations FOR SELECT USING (email = (SELECT nullif(current_setting('app.account_email', true), '')));
DO $$ BEGIN GRANT SELECT, INSERT ON portal_invitations TO aksara_app; END $$;`;

function check(...files: string[]) {
    const dir = mkdtempSync(join(scratch, "case-"));
    mkdirSync(dir, { recursive: true });
    files.forEach((sql, i) => {
        writeFileSync(join(dir, `2027010100000${i}_m${i}.up.sql`), sql);
        writeFileSync(join(dir, `2027010100000${i}_m${i}.down.sql`), "");
    });
    return checkMigrations(dir).map((p) => `${p.rule} ${p.message}`);
}
const swap = (sql: string, from: string, to: string) => {
    if (!sql.includes(from)) throw new Error(`fixture has no ${from}`);
    return sql.replace(from, to);
};

describe("check-migrations", () => {
    test("tables that follow the rules pass", () => {
        expect(check(GOOD, CHILD, TENANT)).toEqual([]);
    });
    test.each([
        ["D11", "Delete strategy: never", "A table"],
        ["D07", "id UUID PRIMARY KEY", "id UUID NOT NULL"],
        ["D07", "    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),\n", ""],
        ["D07", "name TEXT NOT NULL", "name VARCHAR(20) NOT NULL"],
        ["D07", "TIMESTAMPTZ", "TIMESTAMP"],
        ["D13", "CONSTRAINT parents_name_ck CHECK", "CHECK"],
        ["D13", "name TEXT NOT NULL,", "name TEXT NOT NULL UNIQUE,"],
        ["S17", "GRANT UPDATE (name)", "GRANT UPDATE"],
        ["S17", "GRANT SELECT, INSERT ON parents", "GRANT SELECT, INSERT, TRUNCATE ON parents"],
    ])("%s catches a table without %s", (rule, from, to) => {
        const problems = check(swap(GOOD, from, to));
        expect(problems.some((p) => p.startsWith(rule))).toBe(true);
    });
    test("a text column without a CHECK is named", () => {
        const sql = swap(GOOD, "CHECK (char_length(name) BETWEEN 1 AND 100)", "CHECK (id IS NOT NULL)");
        expect(check(sql)).toEqual(["D13 parents.name: TEXT without a CHECK that names it"]);
    });
    test("a table without any grant is a problem", () => {
        expect(check(GOOD.split("DO $$")[0] ?? "")).toEqual(["S17 parents: no GRANT for aksara_app"]);
    });
    test("a foreign key needs an index, an ON DELETE, and a reason for CASCADE", () => {
        expect(check(GOOD, swap(CHILD, "CREATE INDEX children_parent_idx ON children (parent_id);", ""))).toEqual([
            "D02 children (parent_id): foreign key without an index that starts with it",
        ]);
        expect(check(GOOD, swap(CHILD, " ON DELETE RESTRICT", ""))).toEqual(["D13 children (parent_id): foreign key without ON DELETE"]);
        const cascade = swap(CHILD, "RESTRICT", "CASCADE");
        expect(check(GOOD, cascade)).toEqual(["D11 children (parent_id): CASCADE without a line '-- CASCADE children: <reason>'"]);
        expect(check(GOOD, `-- CASCADE children: a child cannot live without its parent.\n${cascade}`)).toEqual([]);
    });
    const partial = (predicate: string, columns = "parent_id") =>
        swap(CHILD, "CREATE INDEX children_parent_idx ON children (parent_id);", `CREATE INDEX children_parent_idx ON children (${columns}) WHERE ${predicate};`);
    test("a partial index on the not-null rows of a foreign key serves it", () => {
        expect(check(GOOD, partial("parent_id IS NOT NULL"))).toEqual([]);
    });
    test.each([
        ["another column", partial("created_at IS NOT NULL")],
        ["a longer predicate", partial("parent_id IS NOT NULL AND created_at IS NOT NULL")],
        ["a predicate that is not IS NOT NULL", partial("created_at IS NULL")],
        ["the key as a later column", partial("id IS NOT NULL", "id, parent_id")],
    ])("a partial index with %s does not serve a foreign key", (_, sql) => {
        expect(check(GOOD, sql)).toEqual(["D02 children (parent_id): foreign key without an index that starts with it"]);
    });
    test("an inline REFERENCES counts as an unnamed foreign key", () => {
        const sql = "-- Delete strategy: hard.\nCREATE TABLE c (id UUID PRIMARY KEY, parent_id UUID NOT NULL REFERENCES parents(id) ON DELETE RESTRICT, created_at TIMESTAMPTZ NOT NULL);\nCREATE INDEX i ON c (parent_id);\nGRANT SELECT ON c TO aksara_app;";
        expect(check(GOOD, sql)).toEqual(["D13 c: 1 constraint(s) without a name"]);
    });
    test("a link table needs no created_at", () => {
        const sql = "-- Delete strategy: hard.\nCREATE TABLE l (parent_id UUID NOT NULL, other_id UUID NOT NULL, PRIMARY KEY (parent_id, other_id));\nGRANT SELECT ON l TO aksara_app;";
        expect(check(GOOD, sql)).toEqual([]);
    });
    test.each([
        ["tenant_id UUID NOT NULL", "tenant_id UUID", "S09"],
        ["ON exams (tenant_id, code)", "ON exams (code)", "S09"],
        ["ALTER TABLE exams ENABLE ROW LEVEL SECURITY;", "", "D16"],
        ["ALTER TABLE exams FORCE ROW LEVEL SECURITY;", "", "D16"],
        ["CREATE POLICY", "-- CREATE POLICY", "D16"],
    ])("a Tenant table without '%s' is a problem", (from, to, rule) => {
        expect(check(swap(TENANT, from, to)).some((p) => p.startsWith(rule))).toBe(true);
    });
    test.each([
        ["D16", "ALTER TABLE exams DISABLE ROW LEVEL SECURITY;"],
        ["D16", "ALTER TABLE exams NO FORCE ROW LEVEL SECURITY;"],
        ["D16", "DROP POLICY exams_tenant ON exams;"],
        ["D16", "CREATE POLICY open_door ON exams USING (true);"],
        ["D16", "CREATE POLICY wrong ON exams USING (tenant_id IS NOT NULL OR current_setting('app.tenant_id', true) = '');"],
        ["D16", "ALTER POLICY exams_tenant ON exams USING (true);"],
        ["S17", "GRANT UPDATE ON exams TO PUBLIC;"],
        ["S17", 'GRANT UPDATE ON exams TO other, "aksara_app";'],
        ["S17", "GRANT ALL ON ALL TABLES IN SCHEMA public TO aksara_app;"],
        ["S17", "GRANT UPDATE ON unknown_table TO aksara_app;"],
        ["S17", "ALTER DEFAULT PRIVILEGES GRANT ALL ON TABLES TO aksara_app;"],
        ["S17", "GRANT pg_write_all_data TO aksara_app;"],
        ["S17", "ALTER ROLE aksara_app BYPASSRLS;"],
    ])("%s: a later '%s' opens the protection again", (rule, sql) => {
        const problems = check(TENANT, `SET LOCAL lock_timeout = '5s';\n${sql}`);
        expect(problems.some((p) => p.startsWith(rule))).toBe(true);
    });
    test("a restrictive policy and a WITH CHECK on the Tenant are fine", () => {
        const sql = `SET LOCAL lock_timeout = '5s';
CREATE POLICY only_open ON exams AS RESTRICTIVE USING (code <> 'x');
CREATE POLICY second ON exams FOR INSERT WITH CHECK (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));`;
        expect(check(TENANT, sql)).toEqual([]);
    });
    test("the own-row read policies and the seat key of ADR 0022 pass", () => {
        expect(check(MEMBERS, INVITATIONS)).toEqual([]);
    });
    test.each([
        ["a third table", `CREATE POLICY exams_own ON exams FOR SELECT USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid));`],
        ["a policy FOR ALL", `CREATE POLICY wide ON portal_members USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid));`],
        ["a changed condition", `CREATE POLICY wide ON portal_members FOR SELECT USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid) OR true);`],
        ["the condition of the other table", `CREATE POLICY wide ON portal_members FOR SELECT USING (email = (SELECT nullif(current_setting('app.account_email', true), '')));`],
        ["an altered condition", `ALTER POLICY portal_members_own ON portal_members USING (true);`],
        ["a write check", `CREATE POLICY wide ON portal_members FOR SELECT USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid)) WITH CHECK (true);`],
    ])("an own-row policy with %s is a problem", (_, sql) => {
        const problems = check(TENANT, MEMBERS, `SET LOCAL lock_timeout = '5s';\n${sql}`);
        expect(problems.some((p) => p.startsWith("D16"))).toBe(true);
    });
    test("the seat key is legal on portal_members only", () => {
        const sql = swap(TENANT, "ON exams (tenant_id, code)", "ON exams (account_id, owner_slot)");
        expect(check(sql).some((p) => p.startsWith("S09 exams"))).toBe(true);
    });
    test("portal_members has no other key without tenant_id", () => {
        const sql = swap(MEMBERS, "UNIQUE (account_id, owner_slot)", "UNIQUE (account_id)");
        expect(check(sql)).toEqual(["S09 portal_members: unique (account_id) does not start with tenant_id"]);
    });
    test("the seat key is legal without a predicate only", () => {
        const seat = "UNIQUE INDEX portal_members_seat_idx ON portal_members (account_id, owner_slot)";
        const lock = "SET LOCAL lock_timeout = '5s';\n";
        expect(check(MEMBERS, `${lock}CREATE ${seat};`)).toEqual([]);
        expect(check(MEMBERS, `${lock}CREATE ${seat} WHERE owner_slot > 1;`)).toEqual([
            "S09 portal_members: unique (account_id, owner_slot) does not start with tenant_id",
        ]);
    });
    test("an own-row policy does not replace the Tenant policy", () => {
        const sql = swap(MEMBERS, "CREATE POLICY portal_members_tenant", "-- CREATE POLICY portal_members_tenant");
        expect(check(sql)).toEqual(["D16 portal_members: no policy on app.tenant_id"]);
    });
    test("a SECURITY DEFINER function needs a fixed search_path and no PUBLIC execute", () => {
        const make = (path: string) => `CREATE FUNCTION f() RETURNS INT LANGUAGE sql SECURITY DEFINER ${path} AS $$ SELECT 1 $$;`;
        expect(check(GOOD, make(""))).toEqual([
            "S17 f(): SECURITY DEFINER without SET search_path",
            "S17 f(): SECURITY DEFINER without REVOKE EXECUTE ... FROM PUBLIC",
        ]);
        expect(check(GOOD, `${make("SET search_path = pg_catalog, pg_temp")}\nREVOKE EXECUTE ON FUNCTION f() FROM PUBLIC;`)).toEqual([]);
    });
    test("a later migration repairs an earlier table", () => {
        const broken = swap(swap(GOOD, "CONSTRAINT parents_name_ck CHECK", "CHECK"), "GRANT UPDATE (name)", "GRANT UPDATE");
        const repair = `SET LOCAL lock_timeout = '5s';
ALTER TABLE parents RENAME CONSTRAINT parents_name_check TO parents_name_ck;
DO $$ BEGIN REVOKE UPDATE ON parents FROM aksara_app; GRANT UPDATE (name) ON parents TO aksara_app; END $$;`;
        expect(check(broken)).toHaveLength(2);
        expect(check(broken, repair)).toEqual([]);
    });
    test("a column that a later migration adds is checked too", () => {
        const add = "SET LOCAL lock_timeout = '5s';\nALTER TABLE parents ADD COLUMN note TEXT;";
        expect(check(GOOD, add)).toEqual(["D13 parents.note: TEXT without a CHECK that names it"]);
        expect(check(GOOD, `${add}\nALTER TABLE parents ADD CONSTRAINT parents_note_ck CHECK (char_length(note) <= 9);`)).toEqual([]);
    });
    test("a change of an existing table needs a lock timeout", () => {
        expect(check(GOOD, "CREATE INDEX parents_created_idx ON parents (created_at);")).toEqual([
            "D17 changes an existing table without SET LOCAL lock_timeout",
        ]);
    });
    test.each(["ALTER TABLE parents DROP COLUMN name;", "ALTER TABLE parents RENAME COLUMN name TO title;", "ALTER TABLE parents ALTER COLUMN name SET NOT NULL;", "DROP TABLE parents;"])(
        "%s needs a D15 line",
        (sql) => {
            const file = `SET LOCAL lock_timeout = '5s';\n${sql}`;
            expect(check(GOOD, file).some((p) => p.startsWith("D15"))).toBe(true);
            expect(check(GOOD, `-- D15: no release reads it any more.\n${file}`).some((p) => p.startsWith("D15"))).toBe(false);
        },
    );
    test("a concurrent index stands alone, outside a transaction", () => {
        const sql = "CREATE INDEX CONCURRENTLY parents_created_idx ON parents (created_at);";
        expect(check(GOOD, sql)).toEqual(["D02 CREATE INDEX CONCURRENTLY needs '-- no-transaction' as the first line"]);
        expect(check(GOOD, `-- no-transaction\n${sql}`)).toEqual([]);
    });
    test("comments and strings are not SQL", () => {
        expect(check(`${GOOD}\n-- DROP TABLE parents;\n/* ALTER TABLE parents DROP COLUMN name; */\nSELECT 'DROP TABLE parents';`)).toEqual([]);
    });
    test("an up file without its down file is a problem", () => {
        const dir = mkdtempSync(join(scratch, "case-"));
        writeFileSync(join(dir, "20270101000000_a.up.sql"), GOOD);
        expect(checkMigrations(dir).map((p) => p.rule)).toEqual(["D01"]);
    });
});
