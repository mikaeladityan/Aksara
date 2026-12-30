import { describe, expect, test } from "vitest";
import { deleteDivisionRefusal, deleteRoleRefusal, hideRefusal, showRefusal } from "./refusals.ts";

const role = (account_count = 0) => ({ account_count });
const division = (
  id: string,
  parent_id: string | null,
  extra: Partial<{
    status: "active" | "inactive";
    is_system: boolean;
    roles: ReturnType<typeof role>[];
  }> = {},
) => ({
  id,
  parent_id,
  status: "active" as "active" | "inactive",
  is_system: false,
  roles: [],
  ...extra,
});

describe("hideRefusal (OR3)", () => {
  test("an active sub-Division refuses first", () => {
    const rows = [division("a", null, { roles: [role(1)] }), division("b", "a")];
    expect(hideRefusal(rows, "a")).toBe("Divisi ini masih punya sub-divisi aktif.");
  });

  test("an Account in a Jabatan refuses", () => {
    const rows = [division("a", null, { roles: [role(0), role(2)] })];
    expect(hideRefusal(rows, "a")).toBe(
      "Masih ada akun di jabatan divisi ini. Pindahkan akunnya dulu.",
    );
  });

  test("a hidden sub-Division and empty Jabatan allow", () => {
    const rows = [
      division("a", null, { roles: [role()] }),
      division("b", "a", { status: "inactive" }),
    ];
    expect(hideRefusal(rows, "a")).toBeUndefined();
  });

  test("a system Division refuses", () => {
    expect(hideRefusal([division("a", null, { is_system: true })], "a")).toBe(
      "Data sistem tidak bisa diubah.",
    );
  });
});

describe("deleteDivisionRefusal (OR4)", () => {
  test.each([
    ["a sub-Division, hidden or not", [division("b", "a", { status: "inactive" })], []],
    ["a Jabatan", [], [role()]],
  ])("%s refuses", (_, below, roles) => {
    const rows = [division("a", null, { roles }), ...below];
    expect(deleteDivisionRefusal(rows, "a")).toBe(
      "Data ini masih dipakai, jadi belum bisa dihapus.",
    );
  });

  test("an unused one allows", () => {
    expect(deleteDivisionRefusal([division("a", null)], "a")).toBeUndefined();
  });
});

describe("showRefusal (OR3)", () => {
  test("only below an active parent", () => {
    const rows = [
      division("a", null, { status: "inactive" }),
      division("b", "a", { status: "inactive" }),
    ];
    expect(showRefusal(rows, "b")).toBe("Divisi ini tersembunyi. Tampilkan dulu divisinya.");
    expect(showRefusal(rows, "a")).toBeUndefined();
  });
});

describe("deleteRoleRefusal (OR4)", () => {
  const actor = { permissions: ["admin_org:read"], all_permissions: false };

  test("an Account refuses", () => {
    expect(deleteRoleRefusal(actor, 1, [])).toBe(
      "Jabatan hanya bisa dihapus bila tidak ada akun di dalamnya.",
    );
  });

  test("a key the actor lacks refuses", () => {
    expect(deleteRoleRefusal(actor, 0, ["admin_accounts:read"])).toBe(
      "Anda tidak memegang izin ini.",
    );
  });

  test("held keys and a Super Admin allow", () => {
    expect(deleteRoleRefusal(actor, 0, ["admin_org:read"])).toBeUndefined();
    const superAdmin = { permissions: [], all_permissions: true };
    expect(deleteRoleRefusal(superAdmin, 0, ["admin_accounts:read"])).toBeUndefined();
  });
});
