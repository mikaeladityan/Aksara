import { describe, expect, test } from "vitest";
import {
  buildTree,
  countsOf,
  descendantIds,
  foldableIds,
  parentChoices,
  pathOf,
  searchTree,
  type TreeNode,
} from "./tree.ts";

const role = (id: string, position: string, account_count = 0) => ({
  id,
  position: { name: position },
  account_count,
});
const division = (
  id: string,
  parent_id: string | null,
  name: string,
  roles: ReturnType<typeof role>[] = [],
  status: "active" | "inactive" = "active",
) => ({ id, parent_id, name, status, roles });

// Direksi → Operasional → (Infrastruktur, Dukungan); Direksi → Keuangan (hidden: Lama).
const rows = [
  division("dk", "d", "Dukungan", [role("r3", "Kepala Unit", 1), role("r4", "Staff", 5)]),
  division("d", null, "Direksi", [role("r1", "C-Level", 1)]),
  division("o", "d", "Operasional", [role("r2", "Manager", 1)]),
  division("i", "o", "Infrastruktur"),
  division("k", "d", "Keuangan"),
  division("l", "o", "Lama", [], "inactive"),
];
rows[0] = division("dk", "o", "Dukungan", [role("r3", "Kepala Unit", 1), role("r4", "Staff", 5)]);

const shape = (nodes: TreeNode<(typeof rows)[number]>[]): unknown[] =>
  nodes.map((node) => (node.children.length ? [node.name, shape(node.children)] : node.name));

describe("buildTree", () => {
  test("has the roots and the children by name", () => {
    expect(shape(buildTree(rows))).toEqual([
      ["Direksi", ["Keuangan", ["Operasional", ["Dukungan", "Infrastruktur", "Lama"]]]],
    ]);
  });

  test("makes a row without its parent a root", () => {
    expect(shape(buildTree(rows.filter((row) => row.id !== "o")))).toEqual([
      ["Direksi", ["Keuangan"]],
      "Dukungan",
      "Infrastruktur",
      "Lama",
    ]);
  });
});

describe("pathOf and descendantIds", () => {
  test("the path goes from the top to the Division", () => {
    expect(pathOf(rows, "dk")).toEqual(["Direksi", "Operasional", "Dukungan"]);
    expect(pathOf(rows, "d")).toEqual(["Direksi"]);
    expect(pathOf(rows, "nope")).toEqual([]);
  });

  test("the descendants leave the Division itself out", () => {
    expect([...descendantIds(rows, "o")].sort()).toEqual(["dk", "i", "l"]);
    expect([...descendantIds(rows, "k")]).toEqual([]);
  });
});

describe("parentChoices", () => {
  test("leaves out itself, its descendants, and the hidden ones", () => {
    expect(parentChoices(rows, "o").map((row) => row.id)).toEqual(["d", "k"]);
  });

  test("a new Division may go below any shown one, by path", () => {
    expect(parentChoices(rows).map((row) => row.id)).toEqual(["d", "k", "o", "dk", "i"]);
  });
});

describe("searchTree", () => {
  const tree = buildTree(rows);
  const found = (text: string, roleIds: string[] = []) => {
    const result = searchTree(tree, text, roleIds);
    return (
      result && {
        visible: [...result.visible].sort(),
        divisions: [...result.divisions].sort(),
        roles: [...result.roles].sort(),
      }
    );
  };

  test("no text and no Account role means no filter", () => {
    expect(searchTree(tree, "  ", [])).toBeUndefined();
  });

  test("a Division name keeps its parents, whatever the case", () => {
    expect(found("infra")).toEqual({ visible: ["d", "i", "o"], divisions: ["i"], roles: [] });
  });

  test("a Jabatan matches by its Posisi", () => {
    expect(found("kepala")).toEqual({ visible: ["d", "dk", "o"], divisions: [], roles: ["r3"] });
  });

  test("the roles of an Account search match too", () => {
    expect(found("sari", ["r2"])).toEqual({ visible: ["d", "o"], divisions: [], roles: ["r2"] });
  });

  test("no match keeps nothing", () => {
    expect(found("zzz")).toEqual({ visible: [], divisions: [], roles: [] });
  });
});

test("the counts of a Division are its own Jabatan and Accounts", () => {
  expect(countsOf(rows[0]!)).toEqual({ roles: 2, accounts: 6 });
  expect(countsOf(division("x", null, "X"))).toEqual({ roles: 0, accounts: 0 });
});

test("only a Division with sub-Divisions can fold", () => {
  expect(foldableIds(buildTree(rows)).sort()).toEqual(["d", "o"]);
});
