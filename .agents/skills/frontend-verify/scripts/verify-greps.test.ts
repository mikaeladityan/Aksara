import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

// Fixtures live in a scratch folder under the OS temp dir, never under apps/ (flow §8.1).
const scratch = mkdtempSync(join(tmpdir(), "verify-greps-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

const script = join(import.meta.dir, "verify-greps.ts");

// `files` paths are relative to apps/admin-web. `extra` paths are relative to the repo root. Every
// folder under apps/ that holds a vite.config.ts counts as a web app.
function run(files: Record<string, string>, ...flags: string[]) {
    return runAt({ ...prefixed("apps/admin-web", files), "apps/admin-web/vite.config.ts": "" }, ...flags);
}

const runUi = (files: Record<string, string>, ...flags: string[]) =>
    runAt({ ...files, "apps/admin-web/vite.config.ts": "" }, ...flags);

function prefixed(base: string, files: Record<string, string>) {
    return Object.fromEntries(Object.entries(files).map(([path, content]) => [`${base}/${path}`, content]));
}

function runAt(extra: Record<string, string>, ...flags: string[]) {
    const root = mkdtempSync(join(scratch, "case-"));
    for (const [path, content] of Object.entries(extra)) {
        const full = join(root, path);
        mkdirSync(dirname(full), { recursive: true });
        writeFileSync(full, content);
    }
    const result = Bun.spawnSync(["bun", script, "--root", root, ...flags]);
    return { code: result.exitCode, out: result.stdout.toString() };
}

// packages/ui holds the primitives in src/components/ui and the composites beside it.
const ui = (cls: string) => ({ "packages/ui/src/components/ui/x.svelte": `<div class="${cls}"></div>\n` });

test("a clean ui file passes with --include-ui", () => {
    const { code, out } = runUi(ui("rounded-md border border-border bg-card shadow-elevated size-8"), "--include-ui");
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

test.each([
    ["rounded-4xl", "oversized radius"],
    ["rounded-t-xl", "oversized radius"],
    ["rounded-b-2xl", "oversized radius"],
    ["rounded-[4px]", "arbitrary radius"],
    ["rounded-[min(var(--radius-md),10px)]", "arbitrary radius"],
    ["bg-black/10", "bg-black"],
    ["h-[18.4px] w-[32px]", "arbitrary px size"],
    ["min-w-[96px]", "arbitrary px size"],
    ["focus-visible:ring-[3px]", "arbitrary px size"],
])("6g flags %s in components/ui with --include-ui", (cls) => {
    const { code, out } = runUi(ui(cls), "--include-ui");
    expect(out).toContain("[6g]");
    expect(code).toBe(1);
});

test("6g allows token radii, calc sizes, and tokens", () => {
    const { code } = runUi(
        ui("rounded-sm rounded-md rounded-lg rounded-full rounded-(--cell-radius) max-w-[calc(100%-2rem)] bg-foreground/20 ring-3"),
        "--include-ui",
    );
    expect(code).toBe(0);
});

test("the default run skips components/ui", () => {
    const { code } = runUi(ui("rounded-4xl bg-black/10"));
    expect(code).toBe(0);
});

test("6g also covers feature code without --include-ui", () => {
    const { code, out } = run({
        "src/lib/features/x/components/x.svelte": `<div class="rounded-[4px]"></div>\n`,
    });
    expect(out).toContain("[6g]");
    expect(code).toBe(1);
});

const feature = (cls: string) => ({
    "src/lib/features/x/components/x.svelte": `<p class="${cls}">x</p>\n`,
});

test.each([
    "text-[9px]",
    "text-[9.5px]",
    "text-[length:9px]",
    "text-[0.5rem]",
    "text-[.6rem]",
    "text-[0.62rem]",
    "text-[0.6249rem]",
    "text-[length:0.5rem]",
    "text-[0.5em]",
    "text-[0.7em]",
    "text-[1.2em]",
    "text-[length:0.9em]",
    "text-[7pt]",
    "text-[7.4pt]",
    "text-[0.6200rem]",
    "text-[0.6000rem]",
    "text-[00.5rem]",
    "text-[9.99px]",
])("6h flags %s (text below 10px)", (cls) => {
    const { code, out } = run(feature(cls));
    expect(out).toContain("[6h]");
    expect(code).toBe(1);
});

test("6h allows 10px and up, token sizes, and variables", () => {
    const { code } = run(
        feature("text-[10px] text-[11px] text-[0.625rem] text-[0.6250rem] text-[10.0px] text-[0.75rem] text-[1rem] text-[7.5pt] text-[8pt] text-xs text-[--size]"),
    );
    expect(code).toBe(0);
});

test("6h also covers components/ui without --include-ui", () => {
    const { code, out } = runUi(ui("text-[9px]"));
    expect(out).toContain("[6h]");
    expect(code).toBe(1);
});

const bad = `<div class="bg-red-500"></div>\n`;

test("scans a second web app under apps/", () => {
    const { code, out } = runAt({
        "apps/admin-web/vite.config.ts": "",
        "apps/portal-web/vite.config.ts": "",
        "apps/portal-web/src/routes/+page.svelte": bad,
    });
    expect(out).toContain("apps/portal-web/src/routes/+page.svelte");
    expect(code).toBe(1);
});

test("scans packages/ui and packages/web-core", () => {
    const ui = runAt({ "apps/admin-web/vite.config.ts": "", "packages/ui/src/components/x.svelte": bad });
    expect(ui.out).toContain("packages/ui/src/components/x.svelte");
    expect(ui.code).toBe(1);
    const core = runAt({
        "apps/admin-web/vite.config.ts": "",
        "packages/web-core/src/x.ts": `import createClient from "openapi-fetch";\n`,
    });
    expect(core.out).toContain("[6e]");
    expect(core.code).toBe(1);
});

test("skips a folder under apps/ without vite.config.ts", () => {
    const { code, out } = runAt({
        "apps/admin-web/vite.config.ts": "",
        "apps/core-api/src/routes/+page.svelte": bad,
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

// ADR 0007: a component sits in a components/ folder at any depth.
test.each([
    "src/lib/features/x/x-form.svelte",
    "src/lib/features/x/login/login-form.svelte",
    "src/lib/features/quota/items/item-row.svelte",
])("6i flags %s outside a components/ folder", (path) => {
    const { code, out } = run({ [path]: "<p>x</p>\n" });
    expect(out).toContain("[6i]");
    expect(out).toContain(path);
    expect(code).toBe(1);
});

test("6i allows components/ at any depth, tests, and .ts files", () => {
    const { code, out } = run({
        "src/lib/features/x/components/x-form.svelte": "<p>x</p>\n",
        "src/lib/features/x/login/components/login-form.svelte": "<p>x</p>\n",
        "src/lib/features/x/x-form.browser.test.ts": "test('x', () => {});\n",
        "src/lib/features/x/draft.svelte.ts": "export class Draft {}\n",
        "src/lib/features/x/schema.ts": "export const s = 1;\n",
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

test("6j flags an import cycle between two features, also from a component", () => {
    const { code, out } = run({
        "src/lib/features/members/components/list.svelte": '<script lang="ts">\n    import { x } from "#lib/features/accounts/queries";\n</script>\n',
        "src/lib/features/accounts/queries.ts": "import { y } from '#lib/features/members/schema';\n",
    });
    expect(out).toContain("[6j]");
    expect(out).toContain("accounts -> members -> accounts");
    expect(code).toBe(1);
});

test("6j counts a re-export as an edge", () => {
    const { code, out } = run({
        "src/lib/features/members/index.ts": 'export { x } from "#lib/features/accounts/queries";\n',
        "src/lib/features/accounts/queries.ts": 'export * from "#lib/features/members/schema";\n',
    });
    expect(out).toContain("accounts -> members -> accounts");
    expect(code).toBe(1);
});

test("6j allows a one-way feature import and imports from tests", () => {
    const { code, out } = run({
        "src/lib/features/members/queries.ts": 'import { x } from "#lib/features/accounts/queries";\n',
        "src/lib/features/accounts/queries.ts": "export const y = 1;\n",
        "src/lib/features/accounts/server.test.ts": 'import { m } from "#lib/features/members/schema";\n',
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

test("6j builds one graph per web app", () => {
    const { code } = runAt({
        "apps/admin-web/vite.config.ts": "",
        "apps/admin-web/src/lib/features/a/a.ts": 'import "#lib/features/b/b";\n',
        "apps/portal-web/vite.config.ts": "",
        "apps/portal-web/src/lib/features/b/b.ts": 'import "#lib/features/a/a";\n',
    });
    expect(code).toBe(0);
});

test("reports SKIPPED when no web app exists", () => {
    const { code, out } = runAt({ "README.md": "" });
    expect(out).toContain("SKIPPED");
    expect(code).toBe(0);
});

test.each([
    "text-muted-foreground/80",
    "text-sidebar-foreground/65",
    "hover:text-foreground/60",
    "dark:text-primary/70",
])("6k flags %s (text opacity, DS-C10)", (cls) => {
    const { code, out } = runUi(ui(cls));
    expect(out).toContain("[6k]");
    expect(code).toBe(1);
});

test("6k allows a background opacity and a text size with a line height", () => {
    const { code } = runUi(ui("bg-primary/8 bg-sidebar-accent/10 border-success/25 ring-ring/50 text-sm/6 text-xs/5 text-2xl/8"));
    expect(code).toBe(0);
});

const component = (line: string) => ({ "src/lib/features/x/components/x.svelte": `${line}\n` });

test.each([
    '<select name="x">',
    "<table>",
    "<dialog open>",
    '<button type="button">Simpan</button>',
    '<input type="date" />',
    '<input type="checkbox" />',
    "if (confirm('Hapus?')) remove();",
    '<span title="Detail">x</span>',
])("6c flags %s (DS-N02)", (line) => {
    const { code, out } = run(component(line));
    expect(out).toContain("[6c]");
    expect(code).toBe(1);
});

test("6c allows shared components, a hidden field, and primitives in packages/ui", () => {
    const { code, out } = runAt({
        "apps/admin-web/vite.config.ts": "",
        "apps/admin-web/src/lib/features/x/components/x.svelte":
            '<Button type="submit">Simpan</Button>\n<Table.Root>\n<input type="hidden" name="id" />\n<Select.Root>\n<Sheet title="Akun baru" />\n',
        "packages/ui/src/components/ui/button.svelte": '<button class="rounded-md">x</button>\n',
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

// FT04: Svelte 5 runes and current SvelteKit modules only.
test.each([
    ["export let name;", "a legacy prop"],
    ["$: total = a + b;", "a legacy reactive statement"],
    ["<Button on:click={save}>", "a legacy event directive"],
    ["<slot />", "a legacy slot"],
    ["import { page } from '$app/stores';", "a removed module"],
    ["import { writable } from 'svelte/store';", "a store"],
    ["const dispatch = createEventDispatcher();", "a legacy dispatcher"],
    ["import { x } from '$lib/x';", "the old alias"],
    ["import { env } from '$env/dynamic/private';", "a removed module"],
])("6l flags %s (%s)", (line) => {
    const { code, out } = run(component(line));
    expect(out).toContain("[6l]");
    expect(code).toBe(1);
});

test("6l allows runes and current modules", () => {
    const { code, out } = run(
        component(
            [
                '<script lang="ts">',
                "    import { page } from '$app/state';",
                "    let { name }: Props = $props();",
                "    const label = $derived(`Halo: ${name}`);",
                "</script>",
                "<Button onclick={save}>{@render children()}</Button>",
                "<p>$: harga</p>",
            ].join("\n"),
        ),
    );
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

test("6m flags {@html}", () => {
    const { code, out } = run(component("{@html question.body}"));
    expect(out).toContain("[6m]");
    expect(code).toBe(1);
});

// DS-M01: an error never goes to a toast. The success and info channels stay.
test.each(["toast.error('x');", 'toast.warning("x");', "<Button onclick={() => toast.error('x')}>"])(
    "6n flags %s (DS-M01)",
    (call) => {
        const { code, out } = run(component(call));
        expect(out).toContain("[6n]");
        expect(code).toBe(1);
    },
);

test("6n allows toast.success, toast.info, and a test that asserts no error toast", () => {
    const { code, out } = run({
        "src/lib/features/x/components/x.svelte": "<Button onclick={() => { toast.success('x'); toast.info('y'); }}>\n",
        "src/lib/features/x/components/x.browser.test.ts": "expect(toast.error).not.toHaveBeenCalled();\n",
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

// FA07: a module lives as long as the server process, so its state is shared by every request.
test.each([
    ["src/lib/features/x/draft.svelte.ts", "export const draft = $state({});"],
    ["src/lib/query.ts", "const client = new QueryClient();"],
    ["src/lib/query.ts", "export let actor: Actor | null = null;"],
])("6o flags module state in %s: %s", (path, line) => {
    const { code, out } = run({ [path]: `${line}\n` });
    expect(out).toContain("[6o]");
    expect(code).toBe(1);
});

test("6o allows state inside a class or a function, and tests", () => {
    const { code, out } = run({
        "src/lib/features/x/draft.svelte.ts": "export class Draft {\n    answers = $state({});\n}\n",
        "src/lib/query.ts": "export function createClient() {\n    let n = 0;\n    return new QueryClient();\n}\n",
        "src/lib/query.test.ts": "let client = new QueryClient();\n",
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

test("6e flags openapi-fetch outside server code", () => {
    const { code, out } = run({ "src/lib/api.ts": 'import createClient from "openapi-fetch";\n' });
    expect(out).toContain("[6e]");
    expect(code).toBe(1);
});

test("6e allows server code and a type-only import", () => {
    const { code, out } = run({
        "src/lib/server/api.ts": 'import createClient from "openapi-fetch";\n',
        "src/lib/features/x/accounts.server.ts": 'import createClient from "openapi-fetch";\n',
        "src/lib/types.ts": 'import type { Client } from "openapi-fetch";\n',
    });
    expect(out).toContain("no hit");
    expect(code).toBe(0);
});

test.each([
    ["src/lib/features/accounts/accounts.server.ts", 'requirePermission(event, "admin_accounts:write");'],
    ["src/routes/(app)/accounts/+page.svelte", "{#if can(data.actor, 'admin_accounts:write')}"],
    ["src/lib/components/nav.ts", 'const items = [{ key: "admin_org:read" }];'],
])("6p flags a key by hand in %s", (path, line) => {
    const { code, out } = run({ [path]: `${line}\n` });
    expect(out).toContain("[6p]");
    expect(code).toBe(1);
});

test("6p allows an operation, a test, and the labels of the permission editor", () => {
    const { code } = run({
        "src/lib/features/accounts/accounts.server.ts": 'requireOperation(event, "POST /admin/accounts");\n',
        "src/lib/features/accounts/accounts.server.test.ts": 'const actor = { permissions: ["admin_accounts:write"] };\n',
        "src/lib/features/organization/permission-labels.ts": 'export const labels = { "admin_org:read": "Lihat" };\n',
        "src/lib/components/card.svelte": '<div class="hover:bg-muted md:flex" style="color:red"></div>\n<a href="mailto:x">x</a>\n',
    });
    expect(code).toBe(0);
});

test("6p knows every key of the backend registry, also with a new action word", () => {
    const { code, out } = runAt({
        "apps/admin-web/vite.config.ts": "",
        "apps/admin-web/src/lib/x.ts": 'const key = "admin_roles:role_change";\n',
        "apps/core-api/src/permission.rs": '#[serde(rename = "admin_roles:role_change")]\nAdminRolesChange,\n',
    });
    expect(out).toContain("[6p]");
    expect(code).toBe(1);
});
