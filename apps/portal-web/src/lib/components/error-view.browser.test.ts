import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import ErrorView from "./error-view.svelte";

test("a missing page shows its own text and only the way home (X4)", async () => {
  await render(ErrorView, { status: 404, message: "Not Found", requestId: "r1" });

  await expect
    .element(page.getByRole("heading", { name: "Halaman tidak ditemukan" }))
    .toBeVisible();
  await expect.element(page.getByText("Periksa alamatnya, atau kembali ke beranda.")).toBeVisible();
  await expect.element(page.getByRole("link", { name: "Ke beranda" })).toBeVisible();
  await expect.element(page.getByRole("button")).not.toBeInTheDocument();
  await expect.element(page.getByText(/Not Found|r1/)).not.toBeInTheDocument();
});

test("any other failure keeps its text, the help code, and a retry", async () => {
  await render(ErrorView, { status: 503, message: "Layanan sedang terganggu.", requestId: "r1" });

  await expect.element(page.getByText("Layanan sedang terganggu.")).toBeVisible();
  await expect.element(page.getByText("Kode bantuan: r1")).toBeVisible();
  await expect.element(page.getByRole("button", { name: "Coba lagi" })).toBeVisible();
});
