// The two tables of the members page (ui.md → Members, Permission matrix, States).
import { expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import MemberTable from "#lib/features/tenants/components/member-table.svelte";
import SentInvitationTable from "#lib/features/tenants/components/sent-invitation-table.svelte";
import { invitationRow, memberRow } from "#lib/testing/members.ts";

const button = (name: string) => page.getByRole("button", { name, exact: true });

const rows = [
  memberRow("1", "Budi Santoso", ["owner"]),
  memberRow("2", "Ani Admin", ["admin"], { own: true }),
  memberRow("3", "Sari Guru", ["teacher"]),
  memberRow("4", "Dodi Ganda", ["teacher", "owner"]),
];

const members = (props: Partial<Record<string, unknown>> = {}) =>
  render(MemberTable, {
    rows,
    refreshing: false,
    filtered: false,
    alone: false,
    canWrite: true,
    canHigh: false,
    onRoles: vi.fn(),
    onRemove: vi.fn(),
    onReset: vi.fn(),
    ...props,
  });

test("an Admin Lembaga sees no action on a Pemilik", async () => {
  await members();
  await expect.element(button("Ubah peran Budi Santoso")).not.toBeInTheDocument();
  await expect.element(button("Hapus Budi Santoso")).not.toBeInTheDocument();
  await expect.element(button("Ubah peran Dodi Ganda")).not.toBeInTheDocument();
  await expect.element(button("Ubah peran Ani Admin")).not.toBeInTheDocument();
  await expect.element(button("Ubah peran Sari Guru")).toBeVisible();
  await expect.element(button("Hapus Sari Guru")).toBeVisible();
  await expect.element(page.getByText("Ini akun Anda sendiri.")).toBeVisible();
});

test("a Pemilik acts on every row but cannot remove the own one", async () => {
  const onRoles = vi.fn();
  const onRemove = vi.fn();
  await members({
    canHigh: true,
    rows: [
      memberRow("1", "Budi Santoso", ["owner"], { own: true }),
      memberRow("2", "Ani Admin", ["admin"]),
    ],
    onRoles,
    onRemove,
  });
  await expect.element(button("Hapus Budi Santoso")).not.toBeInTheDocument();
  await button("Ubah peran Budi Santoso").click();
  await button("Hapus Ani Admin").click();
  expect(onRoles).toHaveBeenCalledWith(expect.objectContaining({ id: rows[0]?.id }));
  expect(onRemove).toHaveBeenCalledWith(expect.objectContaining({ id: rows[1]?.id }));
});

test("without members:write no row has an action", async () => {
  await members({ canWrite: false, canHigh: true });
  await expect
    .element(page.getByRole("button", { name: /Ubah peran|Hapus/ }))
    .not.toBeInTheDocument();
});

test("a row shows name, email, roles, and the day of joining", async () => {
  await members();
  for (const text of ["Sari Guru", "sari.guru@example.test", "Pengajar, Pemilik", "Pengajar"]) {
    await expect.element(page.getByText(text, { exact: true })).toBeVisible();
  }
  await expect.element(page.getByText("31 Des 2026").first()).toBeVisible();
});

test("a filter without a match offers Hapus filter", async () => {
  const onReset = vi.fn();
  await members({ rows: [], filtered: true, onReset });
  await expect.element(page.getByText("Tidak ada anggota yang cocok.")).toBeVisible();
  await button("Hapus filter").click();
  expect(onReset).toHaveBeenCalledOnce();
});

test("one person alone reads that others can help", async () => {
  await members({ rows: [rows[0]], alone: true });
  await expect.element(page.getByText("Undang orang lain untuk membantu.")).toBeVisible();
});

const invitations = (props: Partial<Record<string, unknown>> = {}) =>
  render(SentInvitationTable, {
    rows: [invitationRow("1", "guru@example.test", ["teacher"])],
    refreshing: false,
    tenantId: "0197b1c2-0000-7000-8000-00000000000a",
    canWrite: true,
    canHigh: false,
    onInvite: vi.fn(),
    onWithdraw: vi.fn(),
    onResent: vi.fn(),
    onFailed: vi.fn(),
    keys: new Map<string, string>(),
    ...props,
  });

test("an invitation row has both actions, and none for a high role of an Admin Lembaga", async () => {
  await invitations({
    rows: [
      invitationRow("1", "guru@example.test", ["teacher"]),
      invitationRow("2", "wakil@example.test", ["admin"]),
    ],
  });
  await expect.element(button("Kirim ulang guru@example.test")).toBeVisible();
  await expect.element(button("Tarik guru@example.test")).toBeVisible();
  await expect.element(button("Kirim ulang wakil@example.test")).not.toBeInTheDocument();
  await expect.element(button("Tarik wakil@example.test")).not.toBeInTheDocument();
});

test("no invitation offers Undang anggota", async () => {
  const onInvite = vi.fn();
  await invitations({ rows: [], onInvite });
  await expect.element(page.getByText("Belum ada undangan.")).toBeVisible();
  await button("Undang anggota").click();
  expect(onInvite).toHaveBeenCalledOnce();
});

/** The answer of the action is lost: the resend keeps its key, and the text goes to the page. */
test("a second try of Kirim ulang sends the same key, and the body names the Lembaga of the row", async () => {
  const sent: string[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn((_input: unknown, init?: RequestInit) => {
      sent.push(String(init?.body));
      return Promise.resolve(
        Response.json({ type: "error", status: 503, error: { message: "Gagal terkirim." } }),
      );
    }),
  );
  const onFailed = vi.fn();
  await invitations({ onFailed });
  await button("Kirim ulang guru@example.test").click();
  await expect.poll(() => onFailed.mock.calls.length).toBe(1);
  await button("Kirim ulang guru@example.test").click();
  await expect.poll(() => sent.length).toBe(2);
  const [first, second] = sent.map((body) => new URLSearchParams(body));
  expect(first?.get("tenant_id")).toBe("0197b1c2-0000-7000-8000-00000000000a");
  expect(first?.get("key")).toMatch(/^[0-9a-f-]{36}$/);
  expect(second?.get("key")).toBe(first?.get("key"));
  expect(onFailed).toHaveBeenCalledWith("Gagal terkirim.", undefined);
  vi.unstubAllGlobals();
});
