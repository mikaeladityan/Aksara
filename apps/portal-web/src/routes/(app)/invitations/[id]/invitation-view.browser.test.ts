// The page of one invitation (AC6, AC8, AC18). Both buttons of the decline question (L013).
import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import InvitationView from "#lib/features/tenants/components/invitation-view.svelte";

afterEach(() => vi.unstubAllGlobals());

const invitation = {
  id: "0197b1c2-0000-7000-8000-0000000000dd",
  tenant_name: "Bimbel Cerdas",
  kind: "course" as const,
  city: "Kota Surabaya",
  inviter_name: "Budi Santoso",
  roles: ["teacher" as const, "proctor" as const],
  expires_at: "2027-01-07T02:00:00Z",
};
const props = { failed: false, onRetry: vi.fn(), onAnswered: vi.fn(), onStale: vi.fn() };

const pending = () => {
  const fetch = vi.fn<(url: URL, init: RequestInit) => Promise<Response>>(
    () => new Promise<Response>(() => {}),
  );
  vi.stubGlobal("fetch", fetch);
  return fetch;
};

describe("open invitation", () => {
  test("shows the facts, the warning, and both answers", async () => {
    await render(InvitationView, { ...props, invitation });
    await expect
      .element(page.getByRole("heading", { level: 1 }))
      .toHaveTextContent("Bimbel Cerdas");
    for (const text of [
      "Belum diperiksa Tim Aksara",
      "Bimbel atau kursus",
      "Kota Surabaya",
      "Budi Santoso",
      "Pengajar, Pengawas",
      "7 Jan 2027, 09.00",
      "Terima hanya jika Anda mengenal pengundangnya.",
    ]) {
      await expect.element(page.getByText(text)).toBeVisible();
    }
    await expect.element(page.getByRole("link", { name: "Kembali" })).toHaveAttribute("href", "/");
  });

  test("accept posts the answer once", async () => {
    const fetch = pending();
    await render(InvitationView, { ...props, invitation });
    await page.getByRole("button", { name: "Terima undangan" }).click();
    await expect.poll(() => fetch.mock.calls.length).toBe(1);
    expect(String(fetch.mock.calls[0]?.[0])).toContain("?/accept");
  });

  test("the decline question: Batal sends nothing, the verb declines", async () => {
    const fetch = pending();
    await render(InvitationView, { ...props, invitation });
    const ask = page.getByRole("button", { name: "Tolak", exact: true });
    const question = page.getByRole("alertdialog", {
      name: "Tolak undangan dari Bimbel Cerdas?",
    });

    await ask.click();
    await question.getByRole("button", { name: "Batal" }).click();
    await expect.element(question).not.toBeInTheDocument();
    expect(fetch).not.toHaveBeenCalled();

    await ask.click();
    await question.getByRole("button", { name: "Tolak undangan" }).click();
    await expect.poll(() => fetch.mock.calls.length).toBe(1);
    expect(String(fetch.mock.calls[0]?.[0])).toContain("?/decline");
  });
});

test("an ended or a foreign invitation says so and leads home", async () => {
  await render(InvitationView, { ...props, invitation: null });
  await expect
    .element(page.getByRole("heading", { name: "Undangan ini sudah tidak berlaku." }))
    .toBeVisible();
  await expect.element(page.getByRole("link", { name: "Ke beranda" })).toHaveAttribute("href", "/");
  await expect.element(page.getByRole("button")).not.toBeInTheDocument();
});

test("a failed load offers Coba lagi", async () => {
  const onRetry = vi.fn();
  await render(InvitationView, { ...props, invitation: undefined, failed: true, onRetry });
  await expect.element(page.getByText("Data belum bisa dimuat.")).toBeVisible();
  await page.getByRole("button", { name: "Coba lagi" }).click();
  expect(onRetry).toHaveBeenCalledOnce();
});
