import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Fixture from "./field.fixture.svelte";

test("the label, the hint, and the first error belong to the control", async () => {
  await render(Fixture, {
    required: true,
    hint: "nama@email.com",
    errors: ["Email wajib diisi.", "Email tidak sah."],
  });
  const input = page.getByRole("textbox", { name: "Email" });
  await expect.element(input).toHaveAttribute("aria-invalid", "true");
  await expect.element(input).toHaveAttribute("aria-required", "true");
  await expect.element(input).toHaveAccessibleDescription("nama@email.com Email wajib diisi.");
  await expect.element(page.getByText("Email tidak sah.")).not.toBeInTheDocument();
});

test("a valid control has no error state", async () => {
  await render(Fixture, {});
  const input = page.getByRole("textbox", { name: "Email" });
  await expect.element(input).not.toHaveAttribute("aria-invalid");
  await expect.element(input).not.toHaveAttribute("aria-describedby");
  await expect.element(input).not.toHaveAttribute("aria-required");
});

test("a required field shows the mark, and a short form can leave it out", async () => {
  const marked = await render(Fixture, { required: true });
  await expect.element(page.getByText("*")).toBeVisible();
  await marked.unmount();

  await render(Fixture, { required: true, requiredMark: false });
  await expect.element(page.getByText("*")).not.toBeInTheDocument();
  await expect
    .element(page.getByRole("textbox", { name: "Email" }))
    .toHaveAttribute("aria-required", "true");
});
