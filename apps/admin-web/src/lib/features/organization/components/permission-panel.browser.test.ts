import { describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { actor, registry } from "#lib/testing/permissions.ts";
import PermissionPanel from "./permission-panel.svelte";

const group = registry.groups.find((item) => item.module === "admin_accounts")!;

describe("a card that the last save named", () => {
  test.each(["Anda tidak memegang izin ini.", "Izin Ubah memerlukan izin Lihat."])(
    "gives the reason of the refusal: %s",
    async (refusal) => {
      await render(PermissionPanel, {
        group,
        shown: group.keys,
        draft: ["admin_accounts:write"],
        stored: [],
        actor,
        refused: ["admin_accounts:write"],
        refusal,
        onToggle: vi.fn(),
        onLevel: vi.fn(),
      });
      const card = page.getByRole("checkbox", { name: "Kelola akun" });
      await expect.element(card).toHaveAccessibleDescription(new RegExp(refusal));
    },
  );
});
