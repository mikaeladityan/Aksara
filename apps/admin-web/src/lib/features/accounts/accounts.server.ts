import type { components } from "@aksara/api-client";
import { unwrap } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import type { z } from "zod";
import { requireId } from "#lib/features/organization/require-id.server.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type {
  AccountListBody,
  createAccountForm,
  editAccountForm,
  moveAccountForm,
  reasonForm,
  resetPasswordForm,
} from "./schema.ts";

type Account = components["schemas"]["AdminAccountDto"];
type Reason = z.infer<typeof reasonForm>;

const ref = ({ id, name }: Account["position"]) => ({ id, name });

const row = (account: Account) => ({
  id: account.id,
  name: account.name,
  email: account.email,
  status: account.status,
  locked: account.locked,
  password_reset_required: account.password_reset_required,
  division: ref(account.division),
  position: ref(account.position),
  /** The chart search names the Jabatan of a found account. */
  role_id: account.role.id,
  last_login_at: account.last_login_at ?? null,
  created_at: account.created_at,
  live_session_count: account.live_session_count,
});

const detail = (account: Account) => ({
  ...row(account),
  version: account.version,
  mfa_enrolled: account.mfa_enrolled,
  all_permissions: account.all_permissions,
});

/** What a page needs after a change. */
const saved = ({ id, version, status }: Account) => ({ id, version, status });

export async function listAccounts(event: RequestEvent, query: AccountListBody) {
  await requireOperation(event, "GET /admin/accounts");
  const page = unwrap(await event.locals.api.GET("/admin/accounts", { params: { query } }));
  return { items: page.items.map(row), next_cursor: page.next_cursor ?? null };
}

export async function getAccount(event: RequestEvent, id: string) {
  await requireOperation(event, "GET /admin/accounts/{id}");
  requireId(id);
  return detail(
    unwrap(await event.locals.api.GET("/admin/accounts/{id}", { params: { path: { id } } })),
  );
}

export async function createAccount(
  event: RequestEvent,
  { name, email, password, role_id }: z.infer<typeof createAccountForm>,
) {
  await requireOperation(event, "POST /admin/accounts");
  const body = { name, email, password, role_id };
  return saved(unwrap(await event.locals.api.POST("/admin/accounts", { body })));
}

export async function updateAccount(
  event: RequestEvent,
  id: string,
  { name, email, version }: z.infer<typeof editAccountForm>,
) {
  await requireOperation(event, "PATCH /admin/accounts/{id}");
  requireId(id);
  const answer = await event.locals.api.PATCH("/admin/accounts/{id}", {
    params: { path: { id } },
    body: { name, email, version },
  });
  return saved(unwrap(answer));
}

export async function moveAccount(
  event: RequestEvent,
  id: string,
  { role_id, reason, version }: z.infer<typeof moveAccountForm>,
) {
  await requireOperation(event, "POST /admin/accounts/{id}/role");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/accounts/{id}/role", {
    params: { path: { id } },
    body: { role_id, reason, version },
  });
  return saved(unwrap(answer));
}

export async function suspendAccount(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/accounts/{id}/suspend");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/accounts/{id}/suspend", {
    params: { path: { id } },
    body: { reason },
  });
  return saved(unwrap(answer));
}

export async function reactivateAccount(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/accounts/{id}/reactivate");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/accounts/{id}/reactivate", {
    params: { path: { id } },
    body: { reason },
  });
  return saved(unwrap(answer));
}

export async function unlockAccount(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/accounts/{id}/unlock");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/accounts/{id}/unlock", {
    params: { path: { id } },
    body: { reason },
  });
  return saved(unwrap(answer));
}

/** Answers nothing: no value of this call may reach the browser. */
export async function resetAccountPassword(
  event: RequestEvent,
  id: string,
  { password, reason }: z.infer<typeof resetPasswordForm>,
): Promise<void> {
  await requireOperation(event, "POST /admin/accounts/{id}/password-reset");
  requireId(id);
  unwrap(
    await event.locals.api.POST("/admin/accounts/{id}/password-reset", {
      params: { path: { id } },
      body: { password, reason },
    }),
  );
}

export async function resetAccountMfa(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/accounts/{id}/mfa-reset");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/accounts/{id}/mfa-reset", {
    params: { path: { id } },
    body: { reason },
  });
  return saved(unwrap(answer));
}

export async function revokeAccountSessions(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/accounts/{id}/sessions/revoke");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/accounts/{id}/sessions/revoke", {
    params: { path: { id } },
    body: { reason },
  });
  return saved(unwrap(answer));
}

export type AccountPage = Awaited<ReturnType<typeof listAccounts>>;
export type AccountRow = AccountPage["items"][number];
export type AccountDetail = Awaited<ReturnType<typeof getAccount>>;
