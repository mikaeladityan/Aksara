import { describe, expect, test } from "vitest";
import {
  applyLevel,
  canChange,
  cardAllowed,
  changeChips,
  moduleText,
  permissionText,
  copyFrom,
  diff,
  levelAllowed,
  levelOf,
  searchModules,
  toggle,
} from "./permission-draft.ts";

const AR = "admin_accounts:read";
const AW = "admin_accounts:write";
const OR = "admin_org:read";
const OW = "admin_org:write";
const accounts = { module: "admin_accounts", keys: [AR, AW] };
const org = { module: "admin_org", keys: [OR, OW] };
// A module with three permissions can hold a mix.
const exam = { module: "exam", keys: ["exam:read", "exam:write", "exam:export"] };

const all = { permissions: [], all_permissions: true };
const holding = (...permissions: string[]) => ({ permissions, all_permissions: false });

describe("levelOf", () => {
  test.each([
    [accounts, [], "none"],
    [accounts, [OR], "none"],
    [accounts, [AR], "read"],
    [accounts, [AR, AW], "full"],
    [exam, ["exam:read", "exam:export"], "custom"],
    [accounts, [AW], "custom"],
  ] as const)("%j %j -> %s", (group, draft, level) => {
    expect(levelOf(group, [...draft])).toBe(level);
  });
});

describe("applyLevel", () => {
  test.each([
    ["none", [OR]],
    ["read", [OR, AR]],
    ["full", [OR, AR, AW]],
  ] as const)("%s", (level, expected) => {
    expect(applyLevel(accounts, level, [OR, AW])).toEqual(expected);
  });

  test("a level that changes a key the actor lacks is off", () => {
    const actor = holding(OR, AR);
    expect(levelAllowed(actor, org, "read", [OR])).toBe(true);
    expect(levelAllowed(actor, org, "full", [OR])).toBe(false);
    expect(levelAllowed(actor, org, "none", [OR, OW])).toBe(false);
    expect(levelAllowed(actor, accounts, "read", [AR])).toBe(true);
  });
});

describe("toggle", () => {
  test("a write key adds its read key and reports it", () => {
    expect(toggle([], AW, true)).toEqual({ draft: [AR, AW], added: [AR], dependents: [] });
    expect(toggle([AR], AW, true)).toEqual({ draft: [AR, AW], added: [], dependents: [] });
  });

  test("any action key needs the read key", () => {
    expect(toggle([], "exam:export", true).added).toEqual(["exam:read"]);
  });

  test("removing a read key that others need does nothing before a confirm", () => {
    expect(toggle([OR, AR, AW], AR, false)).toEqual({
      draft: [OR, AR, AW],
      added: [],
      dependents: [AW],
    });
    expect(toggle([OR, AR, AW], AR, false, true)).toEqual({
      draft: [OR],
      added: [],
      dependents: [],
    });
  });

  test("removing a key that nothing needs is at once", () => {
    expect(toggle([AR, AW], AW, false)).toEqual({ draft: [AR], added: [], dependents: [] });
    expect(toggle([AR], AR, false)).toEqual({ draft: [], added: [], dependents: [] });
  });
});

test("diff names what the draft adds and removes", () => {
  expect(diff([AR, OR], [AR, AW])).toEqual({ added: [AW], removed: [OR] });
});

test("an actor changes only the keys that it holds; a Super Admin every key", () => {
  expect(canChange(holding(AR), AR)).toBe(true);
  expect(canChange(holding(AR), AW)).toBe(false);
  expect(canChange(all, AW)).toBe(true);
});

describe("copyFrom", () => {
  test("takes the source", () => {
    expect(copyFrom([AR, AW], [OR], all)).toEqual({ draft: [AR, AW], kept: [] });
  });

  test("keeps the keys that the actor lacks as stored and reports them", () => {
    const actor = holding(AR, AW, OR);
    expect(copyFrom([AR, AW], [OR, OW], actor)).toEqual({ draft: [AR, AW, OW, OR], kept: [OW] });
    expect(copyFrom([OR, OW], [], actor)).toEqual({ draft: [OR], kept: [OW] });
  });

  test("says nothing about a lacked key that both sides hold", () => {
    expect(copyFrom([OR], [OR], holding(AR)).kept).toEqual([]);
  });
});

describe("searchModules", () => {
  const groups = [accounts, org];

  test("an empty text keeps everything", () => {
    expect(searchModules(groups, "  ")).toEqual(groups);
  });

  test("a module name keeps all its permissions", () => {
    expect(searchModules(groups, "akun admin")).toEqual([accounts]);
  });

  test("a permission name or line keeps that permission", () => {
    expect(searchModules(groups, "Kelola organisasi")).toEqual([{ ...org, keys: [OW] }]);
    expect(searchModules(groups, "reset password")).toEqual([{ ...accounts, keys: [AW] }]);
  });

  test("no match gives none", () => {
    expect(searchModules(groups, "zzz")).toEqual([]);
  });
});

describe("cardAllowed", () => {
  test.each([
    ["a held key", holding(AR, AW), [], AW, true],
    ["a lacked key", holding(AR), [], AW, false],
    ["a write key whose read key the actor lacks", holding(AW), [], AW, false],
    ["a write key whose read key is in the draft", holding(AW), [AR], AW, true],
    ["a read key with a lacked dependent", holding(AR), [AR, AW], AR, false],
    ["a read key with a held dependent", holding(AR, AW), [AR, AW], AR, true],
    ["a checked key that the actor lacks", holding(AR), [AR, AW], AW, false],
  ])("%s", (_, actor, draft, key, allowed) => {
    expect(cardAllowed(actor, draft, key)).toBe(allowed);
  });
});

describe("texts", () => {
  test("a module and a key have their names; an unknown one shows as it is", () => {
    expect(moduleText("admin_accounts")).toMatchObject({ label: "Akun admin", group: "Platform" });
    expect(moduleText("exam")).toEqual({ label: "exam", line: "", group: "Lainnya" });
    expect(permissionText(AW).name).toBe("Kelola akun");
    expect(permissionText("exam:read")).toEqual({ name: "exam:read", line: "" });
  });

  test("a chip per change, additions first", () => {
    expect(changeChips([OR], [AW, AR])).toEqual([
      { key: AW, added: true, text: "Akun admin: Kelola akun" },
      { key: AR, added: true, text: "Akun admin: Lihat akun" },
      { key: OR, added: false, text: "Organisasi: Lihat organisasi" },
    ]);
    expect(changeChips([OR], [OR])).toEqual([]);
  });
});
