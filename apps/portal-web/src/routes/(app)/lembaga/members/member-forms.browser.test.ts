// The sheets and dialogs of the members page: roles by right, AB12, keys, and both buttons of each question (L013).
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import InvitationWithdrawDialog from "#lib/features/tenants/components/invitation-withdraw-dialog.svelte";
import MemberInviteSheet from "#lib/features/tenants/components/member-invite-sheet.svelte";
import MemberRemoveDialog from "#lib/features/tenants/components/member-remove-dialog.svelte";
import MemberRolesSheet from "#lib/features/tenants/components/member-roles-sheet.svelte";
import {
  changeRolesForm,
  inviteMemberForm,
  removeMemberForm,
} from "#lib/features/tenants/schema.ts";
import { invitationRow, memberRow } from "#lib/testing/members.ts";
import { TENANT_A, TENANT_B } from "#lib/testing/tenants.ts";

afterEach(() => vi.unstubAllGlobals());

const button = (name: string) => page.getByRole("button", { name, exact: true });
const box = (name: string) => page.getByRole("checkbox", { name, exact: true });
const textbox = (name: string) => page.getByRole("textbox", { name, exact: true });
const question = () => page.getByRole("alertdialog", { name: "Buang perubahan?" });

/** The post stays open, or is lost with `error`. */
function posts(answer?: "error") {
  const sent: string[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn((_input: unknown, init?: RequestInit) => {
      sent.push(String(init?.body));
      return answer
        ? Promise.resolve(
            Response.json({ type: "error", status: 503, error: { message: "Gagal terkirim." } }),
          )
        : new Promise<never>(() => {});
    }),
  );
  return sent;
}

const json = (body: string | undefined) =>
  String(new URLSearchParams(body).get("__superform_json"));

describe("invite", () => {
  async function open(canHigh = false, message?: { type: "error"; text: string; code: string }) {
    const data = await superValidate(zod4(inviteMemberForm), { errors: false });
    data.message = message;
    const onClose = vi.fn();
    const screen = await render(MemberInviteSheet, {
      data,
      open: true,
      tenantId: TENANT_A,
      canHigh,
      onClose,
      onInvited: vi.fn(),
      onGone: vi.fn(),
      onCheck: vi.fn(),
    });
    return { screen, onClose };
  }

  test("an Admin Lembaga has no choice of Pemilik or Admin Lembaga", async () => {
    await open(false);
    for (const role of ["Operator", "Pengajar", "Pengawas"]) {
      await expect.element(box(role)).toBeVisible();
    }
    await expect.element(box("Pemilik")).not.toBeInTheDocument();
    await expect.element(box("Admin Lembaga")).not.toBeInTheDocument();
  });

  test("a Pemilik can give all five", async () => {
    await open(true);
    await expect.element(box("Pemilik")).toBeVisible();
    await expect.element(box("Admin Lembaga")).toBeVisible();
  });

  test("without an email and a role nothing is sent", async () => {
    const sent = posts();
    await open();
    await button("Kirim undangan").click();
    await expect.element(page.getByText("Isi email.")).toBeVisible();
    await expect.element(page.getByText("Pilih minimal satu peran.")).toBeVisible();
    expect(sent).toHaveLength(0);
  });

  test("a second try after a lost answer keeps the key and the Lembaga of the form (AB12)", async () => {
    const sent = posts("error");
    const { screen } = await open();
    await textbox("Email").fill("guru@example.test");
    await box("Pengajar").click();
    await screen.rerender({ tenantId: TENANT_B });
    await button("Kirim undangan").click();
    await expect.element(page.getByText("Status pengiriman belum pasti")).toBeVisible();
    await screen.rerender({ tenantId: TENANT_A });
    await screen.rerender({ tenantId: TENANT_B }); // the page moves again before the retry
    await button("Kirim Ulang").click();
    await expect.poll(() => sent.length).toBe(2);
    const [first, second] = sent.map((body) => json(body));
    for (const body of [first, second]) {
      for (const part of [TENANT_A, "guru@example.test", "teacher"]) expect(body).toContain(part);
      expect(body).not.toContain(TENANT_B);
    }
    const key = /[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[0-9a-f]{4}-[0-9a-f]{12}/.exec(first!)?.[0];
    expect(key).toBeDefined();
    expect(second).toContain(key);
  });

  // After a lost answer, a changed email goes with the same key. The first invitation can exist (DS-M07).
  test("422 idempotency_key_reused offers Periksa Data, and no second send", async () => {
    await open(false, {
      type: "error",
      text: "Permintaan ditolak.",
      code: "idempotency_key_reused",
    });
    await expect.element(page.getByText("Status pengiriman belum pasti")).toBeVisible();
    await expect.element(button("Periksa Data")).toBeVisible();
    await expect.element(button("Kirim Ulang")).not.toBeInTheDocument();
    await expect.element(button("Kirim undangan")).not.toBeInTheDocument();
    await expect.element(page.getByText("Permintaan ditolak.")).not.toBeInTheDocument();
  });

  test("Batal on a changed sheet asks: Batal keeps the draft, Buang closes", async () => {
    const { onClose } = await open();
    const cancel = () => page.getByRole("dialog").getByRole("button", { name: "Batal" });
    await textbox("Email").fill("guru@example.test");
    await cancel().click();
    await question().getByRole("button", { name: "Batal" }).click();
    await expect.element(question()).not.toBeInTheDocument();
    await expect.element(textbox("Email")).toHaveValue("guru@example.test");
    expect(onClose).not.toHaveBeenCalled();
    await cancel().click();
    await question().getByRole("button", { name: "Buang" }).click();
    await expect.poll(() => onClose.mock.calls.length).toBe(1);
  });
});

const sari = memberRow("1", "Sari Guru", ["teacher"]);

describe("roles", () => {
  async function open(
    message?: { type: "error"; text: string; code: string },
    member: typeof sari = sari,
  ) {
    const data = await superValidate(zod4(changeRolesForm), { errors: false });
    data.message = message;
    const onFetch = vi.fn(async () => ({ ...sari, roles: ["proctor" as const], version: 2 }));
    const onClose = vi.fn();
    const screen = await render(MemberRolesSheet, {
      data,
      open: true,
      tenantId: TENANT_A,
      member,
      latest: member,
      canHigh: false,
      onFetch,
      onClose,
      onSaved: vi.fn(),
      onStale: vi.fn(),
      onGone: vi.fn(),
    });
    return { screen, onFetch, onClose };
  }

  const reason = () => textbox("Alasan");

  test("starts with the roles of the member and warns about names and emails", async () => {
    await open();
    await expect.element(box("Pengajar")).toBeChecked();
    await expect.element(box("Operator")).not.toBeChecked();
    await expect.element(box("Pemilik")).not.toBeInTheDocument();
    await expect
      .element(reason())
      .toHaveAccessibleDescription("5 sampai 500 karakter. Jangan tulis nama atau email.");
  });

  test("an email in the reason stays in the sheet", async () => {
    const sent = posts();
    await open();
    await reason().fill("Minta dari sari@example.test");
    await button("Simpan").click();
    await expect.element(page.getByText("Hapus email dari alasan.")).toBeVisible();
    expect(sent).toHaveLength(0);
  });

  test("the same roles in any order are refused, and nothing is sent", async () => {
    const sent = posts();
    await open(undefined, { ...sari, roles: ["teacher", "proctor"] });
    await box("Pengajar").click();
    await box("Pengajar").click(); // now last in the list
    await reason().fill("Ganti tugas");
    await button("Simpan").click();
    await expect.element(page.getByText("Peran belum diubah.")).toBeVisible();
    expect(sent).toHaveLength(0);
  });

  test("after Muat ulang the roles are compared with the new ones", async () => {
    const sent = posts();
    const { screen } = await open();
    await screen.rerender({ latest: { ...sari, version: 2 } });
    await button("Muat ulang").click();
    await expect.element(box("Pengawas")).toBeChecked();
    await reason().fill("Ganti tugas");
    await button("Simpan").click();
    await expect.element(page.getByText("Peran belum diubah.")).toBeVisible();
    expect(sent).toHaveLength(0);
  });

  test("sends the Lembaga, the member, the roles, the reason, and the version (AB12)", async () => {
    const sent = posts();
    const { screen } = await open();
    await screen.rerender({ tenantId: TENANT_B });
    await box("Pengawas").click();
    await reason().fill("Ganti tugas\nmulai Januari");
    await button("Simpan").click();
    await expect.poll(() => sent.length).toBe(1);
    const body = json(sent[0]);
    for (const part of [TENANT_A, sari.id, "teacher", "proctor", "Ganti tugas\\nmulai Januari"]) {
      expect(body).toContain(part);
    }
    expect(body).not.toContain(TENANT_B);
  });

  test("a changed member shows the banner, and Muat ulang asks before it drops the draft", async () => {
    const { screen, onFetch } = await open();
    await reason().fill("Ganti tugas");
    await screen.rerender({ latest: { ...sari, version: 2 } });
    await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
    await button("Muat ulang").click();
    await question().getByRole("button", { name: "Batal" }).click();
    await expect.element(reason()).toHaveValue("Ganti tugas");
    expect(onFetch).not.toHaveBeenCalled();
    await button("Muat ulang").click();
    await question().getByRole("button", { name: "Buang" }).click();
    await expect.element(box("Pengawas")).toBeChecked();
    await expect.element(reason()).toHaveValue("");
  });

  test("409 stale_version offers Muat ulang with the form message", async () => {
    await open({ type: "error", text: "Data ini sudah berubah.", code: "stale_version" });
    await expect.element(button("Muat ulang")).toBeVisible();
  });

  test("an untouched sheet closes without a question", async () => {
    const { onClose } = await open();
    await page.getByRole("dialog").getByRole("button", { name: "Batal" }).click();
    await expect.poll(() => onClose.mock.calls.length).toBe(1);
  });
});

describe("remove", () => {
  const dialog = () => page.getByRole("alertdialog", { name: "Hapus Sari Guru dari Lembaga?" });

  async function open() {
    const data = await superValidate(zod4(removeMemberForm), { errors: false });
    const onCancel = vi.fn();
    const screen = await render(MemberRemoveDialog, {
      data,
      tenantId: TENANT_A,
      member: sari,
      onDone: vi.fn(),
      onGone: vi.fn(),
      onCancel,
    });
    return { screen, onCancel };
  }

  test("Batal sends nothing", async () => {
    const sent = posts();
    const { onCancel } = await open();
    await dialog().getByRole("button", { name: "Batal" }).click();
    expect(onCancel).toHaveBeenCalledOnce();
    expect(sent).toHaveLength(0);
  });

  test("an empty reason and an email stay in the dialog (AC21)", async () => {
    const sent = posts();
    await open();
    await button("Hapus anggota").click();
    await expect.element(page.getByText("Isi alasan minimal 5 karakter.")).toBeVisible();
    await textbox("Alasan").fill("Sudah pindah, sari@example.test");
    await button("Hapus anggota").click();
    await expect.element(page.getByText("Hapus email dari alasan.")).toBeVisible();
    expect(sent).toHaveLength(0);
  });

  test("the verb sends the Lembaga of the dialog, the member, and the reason (AB12)", async () => {
    const sent = posts();
    const { screen } = await open();
    await screen.rerender({ tenantId: TENANT_B });
    await textbox("Alasan").fill("Sudah tidak mengajar");
    await button("Hapus anggota").click();
    await expect.poll(() => sent.length).toBe(1);
    const body = json(sent[0]);
    expect(body).toContain(TENANT_A);
    expect(body).toContain(sari.id);
    expect(body).not.toContain(TENANT_B);
  });
});

describe("withdraw", () => {
  const invitation = invitationRow("9", "guru@example.test", ["teacher"]);
  const dialog = () =>
    page.getByRole("alertdialog", { name: "Tarik undangan untuk guru@example.test?" });

  async function open() {
    const onCancel = vi.fn();
    const screen = await render(InvitationWithdrawDialog, {
      tenantId: TENANT_A,
      invitation,
      onDone: vi.fn(),
      onGone: vi.fn(),
      onEnded: vi.fn(),
      onCancel,
    });
    return { screen, onCancel };
  }

  test("Batal sends nothing", async () => {
    const sent = posts();
    const { onCancel } = await open();
    await dialog().getByRole("button", { name: "Batal" }).click();
    expect(onCancel).toHaveBeenCalledOnce();
    expect(sent).toHaveLength(0);
  });

  test("the verb sends the Lembaga that the dialog was made for (AB12)", async () => {
    const sent = posts();
    const { screen } = await open();
    await screen.rerender({ tenantId: TENANT_B });
    await dialog().getByRole("button", { name: "Tarik undangan" }).click();
    await expect.poll(() => sent.length).toBe(1);
    expect(sent[0]).toBe(`tenant_id=${TENANT_A}&id=${invitation.id}`);
  });

  test("a failure keeps the dialog and its text", async () => {
    posts("error");
    await open();
    await dialog().getByRole("button", { name: "Tarik undangan" }).click();
    await expect.element(dialog().getByRole("alert")).toHaveTextContent("Gagal terkirim.");
  });
});
