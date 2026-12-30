import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

// Fixtures live in a scratch folder under the OS temp dir, never under apps/ (flow §8.1).
const scratch = mkdtempSync(join(tmpdir(), "check-backend-rules-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

const script = join(import.meta.dir, "check-backend-rules.ts");

// Paths are relative to apps/core-api/src/modules. Every module folder in a fixture gets a mod.rs,
// so a case tests one rule and A01 stays quiet unless the case says otherwise.
function run(files: Record<string, string>, ...flags: string[]) {
    const root = mkdtempSync(join(scratch, "case-"));
    const all: Record<string, string> = { "mod.rs": "" };
    for (const path of Object.keys(files)) {
        const parts = path.split("/");
        const depth = parts[0] === "admin" || parts[0] === "portal" ? 2 : 1;
        if (parts.length > depth) {
            all[`${parts.slice(0, depth).join("/")}/mod.rs`] = "";
            if (depth === 2) all[`${parts[0]}/mod.rs`] = "";
        }
    }
    Object.assign(all, files);
    for (const [path, content] of Object.entries(all)) {
        const full = join(root, "apps/core-api/src/modules", path);
        mkdirSync(dirname(full), { recursive: true });
        writeFileSync(full, content);
    }
    const result = Bun.spawnSync(["bun", script, "--root", root, ...flags]);
    return { code: result.exitCode, out: result.stdout.toString() };
}

test("a clean module passes", () => {
    const { code, out } = run({
        "members/service.rs": "use super::repository;\npub struct MembersService;\n",
        "members/repository.rs": 'pub(super) async fn find() { sqlx::query!("SELECT 1"); }\n',
    });
    expect(out).toContain("no violation");
    expect(code).toBe(0);
});

test("A02 catches a domain module's repository", () => {
    const { code, out } = run({ "admin/accounts/service.rs": "use crate::modules::members::repository;\n" });
    expect(out).toContain("A02 apps/core-api/src/modules/admin/accounts/service.rs:1");
    expect(code).toBe(1);
});

test("A02 reads a renamed import and keeps a last segment that holds 'as'", () => {
    const renamed = run({ "admin/accounts/service.rs": "use crate::modules::members::repository as repo;\n" });
    expect(renamed.out).toContain("A02");
    expect(renamed.code).toBe(1);
    const kept = run({ "admin/accounts/service.rs": "use crate::modules::members::{Database, MembersService};\n" });
    expect(kept.code).toBe(0);
});

test("A02 catches an identity module's repository", () => {
    const { code, out } = run({ "admin/accounts/service.rs": "use crate::modules::admin::members::repository;\n" });
    expect(out).toContain("A02 apps/core-api/src/modules/admin/accounts/service.rs:1");
    expect(code).toBe(1);
});

test("A02 catches an identity module's model through super::super", () => {
    const { code, out } = run({ "admin/accounts/service.rs": "use super::super::members::model::Row;\n" });
    expect(out).toContain("A02");
    expect(code).toBe(1);
});

test("A02 allows a module's own repository from a nested service file", () => {
    const { code, out } = run({
        "admin/accounts/service/org.rs": "use crate::modules::admin::accounts::repository;\n",
    });
    expect(out).toContain("no violation");
    expect(code).toBe(0);
});

test("A04 catches SQL outside repository.rs", () => {
    const { code, out } = run({ "members/service.rs": 'fn f() { sqlx::query_scalar("SELECT 1"); }\n' });
    expect(out).toContain("A04 apps/core-api/src/modules/members/service.rs:1");
    expect(code).toBe(1);
});

test("A04 catches a QueryBuilder outside repository.rs", () => {
    const { code, out } = run({ "members/service.rs": "use sqlx::QueryBuilder;\n" });
    expect(out).toContain("A04");
    expect(code).toBe(1);
});

test("A04 allows SQL in a repository/ folder", () => {
    const { code } = run({ "members/repository/list.rs": 'fn f() { sqlx::query!("SELECT 1"); }\n' });
    expect(code).toBe(0);
});

test("A04 catches axum in a service file", () => {
    const { code, out } = run({ "portal/auth/service/signin.rs": "use axum::http::StatusCode;\n" });
    expect(out).toContain("A04 apps/core-api/src/modules/portal/auth/service/signin.rs:1");
    expect(code).toBe(1);
});

test("A04 ignores axum in a comment", () => {
    const { code } = run({ "members/service.rs": "//! No axum here (A04).\n" });
    expect(code).toBe(0);
});

test("a brace in a multi-line string or a block comment does not end a test block", () => {
    const { code, out } = run({
        "members/service.rs": [
            "#[cfg(test)]",
            "mod tests {",
            '    fn f() { sqlx::query("UPDATE x SET y = \'{}\'',
            '        WHERE z = 1 }"); }',
            "    /** } **/",
            '    fn g() { let c = \'}\'; sqlx::query("SELECT 1"); }',
            "}",
            'fn h() { sqlx::query("SELECT 2"); }',
            "",
        ].join("\n"),
    });
    expect(out).toContain("A04 apps/core-api/src/modules/members/service.rs:8");
    expect(out).not.toContain("service.rs:6");
    expect(code).toBe(1);
});

test("checks skip an in-file #[cfg(test)] module", () => {
    const { code, out } = run({
        "members/service.rs": [
            "pub struct MembersService;",
            "#[cfg(test)]",
            "mod tests {",
            "    fn count() { let s = format!(\"{}\", 1); sqlx::query_scalar(\"SELECT 1\"); }",
            "}",
            "",
        ].join("\n"),
    });
    expect(out).toContain("no violation");
    expect(code).toBe(0);
});

test("code after a #[cfg(test)] block is checked again", () => {
    const { code, out } = run({
        "members/service.rs": ["#[cfg(test)]", "mod tests {", "}", 'fn f() { sqlx::query("SELECT 1"); }', ""].join("\n"),
    });
    expect(out).toContain("A04 apps/core-api/src/modules/members/service.rs:4");
    expect(code).toBe(1);
});

test("checks skip a child file declared #[cfg(test)] and its own children", () => {
    const { code, out } = run({
        "portal/auth/service.rs": "#[cfg(test)]\nmod session;\nmod profile;\n",
        "portal/auth/service/session.rs": 'fn f() { sqlx::query("SELECT 1"); }\nmod deep;\n',
        "portal/auth/service/session/deep.rs": 'fn f() { sqlx::query("SELECT 1"); }\n',
        "portal/auth/service/profile.rs": "#[cfg(test)]\nmod tests;\n",
        "portal/auth/service/profile/tests.rs": 'fn f() { sqlx::query("SELECT 1"); }\n',
    });
    expect(out).toContain("no violation");
    expect(code).toBe(0);
});

test("a child file without #[cfg(test)] is checked", () => {
    const { code, out } = run({
        "portal/auth/service.rs": "mod profile;\n",
        "portal/auth/service/profile.rs": 'fn f() { sqlx::query("SELECT 1"); }\n',
    });
    expect(out).toContain("A04 apps/core-api/src/modules/portal/auth/service/profile.rs:1");
    expect(code).toBe(1);
});

test("A06 catches a global in a module", () => {
    const { code, out } = run({ "members/service.rs": "static POOL: OnceLock<PgPool> = OnceLock::new();\n" });
    expect(out).toContain("A06 apps/core-api/src/modules/members/service.rs:1");
    expect(code).toBe(1);
});

test("A06 allows a plain static constant", () => {
    const { code } = run({ "members/service.rs": 'static QUEUE: &str = "members.mail";\n' });
    expect(code).toBe(0);
});

test("A01 catches a helpers.rs in a module", () => {
    const { code, out } = run({ "members/helpers.rs": "" });
    expect(out).toContain("A01 apps/core-api/src/modules/members/helpers.rs");
    expect(code).toBe(1);
});

test("A01 catches a module folder without mod.rs", () => {
    const root = run({ "members/service.rs": "" });
    expect(root.code).toBe(0);
    const { code, out } = runRaw({ "apps/core-api/src/modules/mod.rs": "", "apps/core-api/src/modules/members/service.rs": "" });
    expect(out).toContain("A01 apps/core-api/src/modules/members");
    expect(code).toBe(1);
});

test("A03 catches a cycle between two domain modules", () => {
    const { code, out } = run({
        "members/service.rs": "use crate::modules::tenants::TenantsService;\n",
        "tenants/service.rs": "use crate::modules::members::MembersService;\n",
    });
    expect(out).toContain("A03 cycle: members -> tenants -> members");
    expect(code).toBe(1);
});

test("A03 catches a domain module that imports an identity folder", () => {
    const { code, out } = run({ "members/service.rs": "use crate::modules::admin::auth::Actor;\n" });
    expect(out).toContain("A03 apps/core-api/src/modules/members/service.rs:1");
    expect(code).toBe(1);
});

test("A03 catches admin and main importing each other", () => {
    const { code, out } = run({ "portal/auth/service.rs": "use crate::modules::{members::MembersService, admin::auth::AuthService};\n" });
    expect(out).toContain("A03 apps/core-api/src/modules/portal/auth/service.rs:1");
    expect(out).toContain("admin/auth");
    expect(code).toBe(1);
});

test("A03 resolves super::super to the sibling module", () => {
    const { code, out } = run({ "portal/auth/service.rs": "use super::super::super::admin::auth::AuthService;\n" });
    expect(out).toContain("A03");
    expect(code).toBe(1);
});

test("A03 allows an identity module that calls a domain service and its own identity", () => {
    const { code, out } = run({
        "admin/accounts/service.rs": "use crate::modules::admin::auth::Actor;\nuse crate::modules::members::MembersService;\n",
    });
    expect(out).toContain("no violation");
    expect(code).toBe(0);
});

test("A03 ignores imports in test code", () => {
    const { code } = run({
        "members/service.rs": "#[cfg(test)]\nmod tests {\n    use crate::modules::portal::auth::test_support;\n}\n",
    });
    expect(code).toBe(0);
});

function runRaw(files: Record<string, string>) {
    const root = mkdtempSync(join(scratch, "raw-"));
    for (const [path, content] of Object.entries(files)) {
        const full = join(root, path);
        mkdirSync(dirname(full), { recursive: true });
        writeFileSync(full, content);
    }
    const result = Bun.spawnSync(["bun", script, "--root", root]);
    return { code: result.exitCode, out: result.stdout.toString() };
}

const lines = (n: number) => Array.from({ length: n }, (_, i) => `const A${i}: u8 = 0;`).join("\n");

test("G16 catches a file above 500 lines and names its size", () => {
    const { code, out } = run({ "members/service.rs": lines(501) });
    expect(out).toContain("G16 apps/core-api/src/modules/members/service.rs");
    expect(out).toContain("501 lines");
    expect(code).toBe(1);
});

test("G16 allows 500 lines and does not count tests", () => {
    const file = `${lines(500)}\n#[cfg(test)]\nmod tests {\n${lines(300)}\n}\n`;
    expect(run({ "members/service.rs": file }).code).toBe(0);
    const child = { "members/mod.rs": "#[cfg(test)]\nmod tests;\n", "members/tests.rs": lines(900) };
    expect(run(child).code).toBe(0);
});

test("G16 checks the shared crates too", () => {
    const { code, out } = run({ "../../../../crates/platform/src/jobs.rs": lines(501) });
    expect(out).toContain("G16 crates/platform/src/jobs.rs");
    expect(code).toBe(1);
});

const registry = {
    "../permission.rs":
        'pub enum Permission {\n    /// Read.\n    #[serde(rename = "orders:read")]\n    OrdersRead,\n    #[serde(rename = "orders:write")]\n    OrdersWrite,\n}\n',
};
const handler = (extension: string, variant: string) =>
    `#[utoipa::path(\n    get, path = "/{id}",\n${extension})]\npub(super) async fn get(actor: Actor) -> Result<(), AppError> {\n    actor.require(Permission::${variant})?;\n    Ok(())\n}\n`;
const documented = (key: string) => `    extensions(("x-permission" = json!("${key}"))),\n`;

test("H08 allows a documented key that equals the required one", () => {
    expect(run({ ...registry, "orders/handlers.rs": handler(documented("orders:read"), "OrdersRead") }).code).toBe(0);
});

test("H08 catches a documented key that differs from the required one", () => {
    const { code, out } = run({ ...registry, "orders/handlers.rs": handler(documented("orders:read"), "OrdersWrite") });
    expect(out).toContain("H08 apps/core-api/src/modules/orders/handlers.rs:1");
    expect(out).toContain("orders:write");
    expect(code).toBe(1);
});

test("H08 catches a handler without a key in a file that documents keys", () => {
    const file = handler(documented("orders:read"), "OrdersRead") + handler("", "OrdersWrite");
    const { code, out } = run({ ...registry, "orders/handlers.rs": file });
    expect(out).toContain("H08 apps/core-api/src/modules/orders/handlers.rs:9");
    expect(code).toBe(1);
});

test("H08 catches a handler that documents no key", () => {
    const { code, out } = run({ ...registry, "orders/handlers.rs": handler("", "OrdersWrite") });
    expect(out).toContain("documents no x-permission; the handler requires orders:write");
    expect(code).toBe(1);
});

test("H08 wants authenticated with a bearer token and public without one", () => {
    const own = (key: string, security: string) =>
        `#[utoipa::path(\n    get, path = "/me",\n${security}${documented(key)})]\npub(super) async fn me(session: Session) -> Result<(), AppError> {\n    Ok(())\n}\n`;
    const bearer = '    security(("bearer" = [])),\n';
    expect(run({ ...registry, "orders/handlers.rs": own("authenticated", bearer) + own("public", "") }).code).toBe(0);
    for (const file of [own("public", bearer), own("authenticated", "")]) {
        expect(run({ ...registry, "orders/handlers.rs": file }).code).toBe(1);
    }
});

test("H08 reads the gate of the handler itself, not of a helper below it or of a comment", () => {
    const open = (body: string) =>
        `#[utoipa::path(\n    get, path = "/{id}",\n    security(("bearer" = [])),\n${documented("orders:write")})]\npub(super) async fn get(actor: Actor) -> Result<(), AppError> {\n${body}    Ok(())\n}\n`;
    const helper = "\nfn check(actor: &Actor) -> Result<(), AppError> {\n    actor.require(Permission::OrdersWrite)\n}\n";
    const call = "actor.require(Permission::OrdersWrite)?;";
    const fakes = [`    // ${call}\n`, `    /* ${call} */\n`, `    /*\n    ${call}\n    */\n`, `    let _ = "${call}";\n`];
    for (const file of [open("") + helper, ...fakes.map(open)]) {
        const { code, out } = run({ ...registry, "orders/handlers.rs": file });
        expect(out).toContain("documents orders:write, but requires authenticated");
        expect(code).toBe(1);
    }
});

test("H08 reads the documented key from the annotation, not from a comment or the body", () => {
    const text = '"x-permission" = json!("orders:write")';
    const file = (annotation: string, body: string) =>
        `#[utoipa::path(\n    get, path = "/{id}",\n${annotation})]\npub(super) async fn get(actor: Actor) -> Result<(), AppError> {\n    actor.require(Permission::OrdersWrite)?;\n${body}    Ok(())\n}\n`;
    for (const source of [file("", `    /* ${text} */\n`), file(`    // extensions((${text})),\n`, ""), file(`    /* ${text} */\n`, "")]) {
        const { code, out } = run({ ...registry, "orders/handlers.rs": source });
        expect(out).toContain("documents no x-permission");
        expect(code).toBe(1);
    }
});

test("H08 compares the documented reference with the required one", () => {
    const options = (documented: string, required: string) =>
        `#[utoipa::path(\n    get, path = "/options",\n    extensions(("x-reference" = json!("${documented}"))),\n)]\npub(super) async fn options(actor: Actor) -> Result<(), AppError> {\n    require_reference(&actor, Reference::${required})?;\n    Ok(())\n}\n`;
    expect(run({ ...registry, "orders/handlers.rs": options("event_package", "EventPackage") }).code).toBe(0);
    const { code, out } = run({ ...registry, "orders/handlers.rs": options("position", "Division") });
    expect(out).toContain("documents reference position, but requires division");
    expect(code).toBe(1);
});
