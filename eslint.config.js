// Lint of every web app and frontend package, run once from the root: `bun run lint:web`.
// The tools need the TypeScript 6 API, so the root holds TypeScript 6; the apps compile with 7.
// Each rule names the ID of .agents/skills/frontend-dev-flow/references/rules.md.
// verify-greps.ts covers what a pattern can see; scripts/lint-web.test.ts proves this file.
import js from "@eslint/js";
import pluginQuery from "@tanstack/eslint-plugin-query";
import { defineConfig, globalIgnores } from "eslint/config";
import svelte from "eslint-plugin-svelte";
import globals from "globals";
import tseslint from "typescript-eslint";

const STATE_LIBRARIES = ["zustand", "jotai", "mobx", "valtio", "redux", "@tanstack/svelte-store"];

export default defineConfig([
  globalIgnores([
    "**/build",
    "**/.svelte-kit",
    "**/test-results",
    "**/playwright-report",
    "packages/api-client/src/schema.d.ts",
    "packages/api-client/src/operations.ts",
  ]),
  js.configs.recommended,
  tseslint.configs.recommended,
  svelte.configs.recommended,
  pluginQuery.configs["flat/recommended"],
  { languageOptions: { globals: { ...globals.browser, ...globals.node } } },
  {
    files: ["**/*.svelte", "**/*.svelte.ts"],
    languageOptions: { parserOptions: { parser: tseslint.parser } },
  },
  {
    // The compiler checks names. `no-undef` does not know types or runes in .svelte.ts files.
    files: ["**/*.ts", "**/*.svelte"],
    rules: { "no-undef": "off" },
  },
  {
    rules: {
      "@typescript-eslint/no-explicit-any": "error", // FT01
      "@typescript-eslint/ban-ts-comment": [
        "error",
        { "ts-expect-error": "allow-with-description" },
      ], // FT01
      "no-restricted-imports": [
        "error",
        {
          patterns: [
            { group: ["$lib", "$lib/*", "@/*", "~/*"], message: "Use #lib/... (FA05)." },
            { group: ["../../*"], message: "Use #lib/... across folders (FA05)." },
            { group: ["$env/*"], message: "Use $app/env or $app/env/private (FT04, FS05)." },
          ],
          paths: [
            { name: "svelte/store", message: "Use a rune class in context (FT04, FT07)." },
            { name: "$app/stores", message: "Use $app/state (FT04)." },
            { name: "axios", message: "Use the API client in server code (FA02)." },
            ...STATE_LIBRARIES.map((name) => ({
              name,
              message: "TanStack Query, the URL, or a rune class (FA06, FT07).",
            })),
          ],
        },
      ],
      "no-restricted-syntax": [
        "error",
        {
          selector: "MemberExpression[object.name='z'][property.name='coerce']",
          message: "No z.coerce (FF04).",
        },
        {
          selector:
            "MemberExpression[property.name=/^(ensure|fetch|prefetch)(Infinite)?Query(Data)?$/]",
          message: "Deprecated. Use queryClient.query (FD05).",
        },
        {
          selector: "SvelteDirective[kind='Action']",
          message: "`use:` is deprecated. Use {@attach fromAction(x)} or an attachment (FT04).",
        },
        {
          selector: "SvelteDirective[kind='Class']",
          message: "`class:` is deprecated. Use class={[...]} (FT04).",
        },
        {
          selector: "ImportSpecifier[imported.name=/^(invalidateAll|refreshAll)$/]",
          message: "Runs every load again. Name what changed with `refresh(key)` (FD05).",
        },
        {
          selector:
            "ImportDeclaration[source.value=/^#(lib|ui)\\u002F.*[^.][^.][^.]$/]:not([source.value=/\\.(ts|svelte|css|json)$/])",
          message: "Write the file extension: #lib/x.ts (FA05).",
        },
      ],
    },
  },
]);
