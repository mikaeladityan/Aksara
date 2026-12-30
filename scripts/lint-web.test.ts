import { expect, test } from "bun:test";
import { join } from "node:path";
import { ESLint } from "eslint";

// Proves that eslint.config.js catches each rule of the frontend catalog that a grep cannot see.
// The text is linted under the path of a real app folder; no file is written.
const root = join(import.meta.dir, "..");
const eslint = new ESLint({ cwd: root });

async function rules(file: string, text: string): Promise<string[]> {
    const [result] = await eslint.lintText(text, { filePath: join(root, "apps/admin-web/src", file) });
    return (result?.messages ?? []).map((m) => m.ruleId ?? `fatal: ${m.message}`);
}

const script = (code: string, markup = "") => `<script lang="ts">\n  ${code}\n</script>\n\n${markup}\n`;

test("clean Svelte and TypeScript code passes", async () => {
    const component = script(
        'import { page } from "$app/state";\n  type Props = { items: { id: string; name: string }[] };\n  let { items }: Props = $props();\n  const path = $derived(page.url.pathname);',
        "<p>{path}</p>\n{#each items as item (item.id)}\n  <p>{item.name}</p>\n{/each}",
    );
    expect(await rules("lib/features/x/components/list.svelte", component)).toEqual([]);
    expect(await rules("lib/features/x/labels.ts", "export const a: string = 'x';\n")).toEqual([]);
});

test("runes work in a .svelte.ts file", async () => {
    const text = "export class Draft {\n  open = $state(false);\n  label = $derived(this.open ? 'a' : 'b');\n}\n";
    expect(await rules("lib/features/x/draft.svelte.ts", text)).toEqual([]);
});

const ts = "lib/features/x/queries.ts";
const svelte = "lib/features/x/components/x.svelte";

test.each([
    ["FT01 any", ts, "export const f = (x: any) => x;\n", "@typescript-eslint/no-explicit-any"],
    ["FT01 a bare ts-expect-error", ts, "// @ts-expect-error\nexport const a: number = 'x';\n", "@typescript-eslint/ban-ts-comment"],
    ["an unused variable", svelte, script("const unused = 1;"), "@typescript-eslint/no-unused-vars"],
    ["FA05 $lib", ts, 'import { a } from "$lib/a";\nexport { a };\n', "no-restricted-imports"],
    ["FA05 a climb across features", ts, 'import { a } from "../../y/schema";\nexport { a };\n', "no-restricted-imports"],
    ["FT04 a store", ts, 'import { writable } from "svelte/store";\nexport { writable };\n', "no-restricted-imports"],
    ["FT07 a state library", ts, 'import { create } from "zustand";\nexport { create };\n', "no-restricted-imports"],
    ["FA02 axios", ts, 'import axios from "axios";\nexport { axios };\n', "no-restricted-imports"],
    ["FF04 z.coerce", ts, "declare const z: { coerce: { number(): unknown } };\nexport const n = z.coerce.number();\n", "no-restricted-syntax"],
    ["FD05 a deprecated query method", ts, "declare const q: { prefetchQuery(): void };\nq.prefetchQuery();\n", "no-restricted-syntax"],
    ["FT04 a deprecated action", svelte, script('import { x } from "./x.ts";', "<form use:x></form>"), "no-restricted-syntax"],
    ["FT04 a deprecated class directive", svelte, script("let { a }: { a: boolean } = $props();", "<p class:b={a}>x</p>"), "no-restricted-syntax"],
    ["FD05 a reload of everything", ts, 'import { refreshAll } from "$app/navigation";\nvoid refreshAll();\n', "no-restricted-syntax"],
    ["FA05 an import without its extension", ts, 'import { a } from "#lib/query/bff";\nexport { a };\n', "no-restricted-syntax"],
    ["FT08 an each block without a key", svelte, script("let { items }: { items: string[] } = $props();", "{#each items as item}<p>{item}</p>{/each}"), "svelte/require-each-key"],
    ["FS03 raw HTML", svelte, script("let { body }: { body: string } = $props();", "{@html body}"), "svelte/no-at-html-tags"],
    ["FA06 a query key without a value it reads", ts, 'import { queryOptions } from "@tanstack/svelte-query";\nexport const o = (id: string) => queryOptions({ queryKey: ["a"], queryFn: () => fetch(id) });\n', "@tanstack/query/exhaustive-deps"],
])("%s fails", async (_name, file, text, rule) => {
    expect(await rules(file, text)).toContain(rule);
});
