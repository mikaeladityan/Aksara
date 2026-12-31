import { describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { TENANT_A, TENANT_B } from "#lib/testing/tenants.ts";
import TenantSwitcher from "./tenant-switcher.svelte";
import "#lib/testing/styles.css";

const tenants = [
  { id: TENANT_A, name: "Bimbel Cerdas" },
  { id: TENANT_B, name: "SMAN 5 Surabaya" },
];
const show = (activeId: string | null, list = tenants, onSwitch = vi.fn()) =>
  render(TenantSwitcher, { tenants: list, activeId, onSwitch });

describe("switcher", () => {
  test("is not there without a Lembaga", async () => {
    await show(null, []);
    await expect.element(page.getByRole("button")).not.toBeInTheDocument();
  });

  test("names the active Lembaga and marks it in the list", async () => {
    await show(TENANT_A);
    await page.getByRole("button", { name: "Lembaga: Bimbel Cerdas" }).click();
    await expect
      .element(page.getByRole("menuitemradio", { name: "Bimbel Cerdas" }))
      .toHaveAttribute("aria-checked", "true");
    await expect
      .element(page.getByRole("menuitemradio", { name: "SMAN 5 Surabaya" }))
      .toHaveAttribute("aria-checked", "false");
  });

  test("asks for the other one, and never for the active one", async () => {
    const onSwitch = vi.fn();
    await show(TENANT_A, tenants, onSwitch);
    const button = page.getByRole("button", { name: "Lembaga: Bimbel Cerdas" });
    await button.click();
    await page.getByRole("menuitemradio", { name: "Bimbel Cerdas" }).click();
    expect(onSwitch).not.toHaveBeenCalled();
    await userEvent.keyboard("{Escape}");
    await button.click();
    await page.getByRole("menuitemradio", { name: "SMAN 5 Surabaya" }).click();
    expect(onSwitch.mock.calls).toEqual([[TENANT_B]]);
  });

  test("asks to choose when no Lembaga is active", async () => {
    await show(null);
    await expect.element(page.getByRole("button", { name: "Pilih Lembaga" })).toBeVisible();
  });

  test.each([390, 1280])("a long name stays on screen at %i px", async (width) => {
    await page.viewport(width, 800);
    const name = "N".repeat(100);
    await show(TENANT_A, [{ id: TENANT_A, name }]);
    const button = page.getByRole("button", { name: `Lembaga: ${name}` });
    await expect.element(button).toBeVisible();
    expect(button.element().getBoundingClientRect().width).toBeLessThanOrEqual(width / 2);
  });
});
