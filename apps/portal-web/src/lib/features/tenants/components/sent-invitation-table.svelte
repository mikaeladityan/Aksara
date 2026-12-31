<script lang="ts">
  import { DataTable, type DataColumn } from "@aksara/ui/data-table";
  import { EmptyState } from "@aksara/ui/empty-state";
  import { Button } from "@aksara/ui/ui/button";
  import { formatDate } from "@aksara/web-core/format";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { SvelteSet } from "svelte/reactivity";
  import { enhance } from "$app/forms";
  import {
    actionSubmit,
    isRefusal,
    type ActionFailure,
  } from "#lib/features/tenants/action-submit.ts";
  import { roleNames } from "#lib/features/tenants/labels.ts";
  import { reachable } from "#lib/features/tenants/member-rules.ts";
  import type { SentInvitation } from "#lib/features/tenants/members.server.ts";

  type Props = {
    /** Undefined until the first load answers. */
    rows: SentInvitation[] | undefined;
    refreshing: boolean;
    /** The Lembaga of the page. Each resend form carries it (AB12). */
    tenantId: string;
    canWrite: boolean;
    canHigh: boolean;
    onInvite: () => void;
    onWithdraw: (row: SentInvitation) => void;
    onResent: () => void;
    onFailed: (text: string, code?: string) => void;
    /**
     * The Idempotency-Key of each row (FS09). The page holds it: a change of the tab makes this table anew, and the
     * try after a lost answer must send the same key.
     */
    keys: Map<string, string>;
  };
  let {
    rows,
    refreshing,
    tenantId,
    canWrite,
    canHigh,
    onInvite,
    onWithdraw,
    onResent,
    onFailed,
    keys,
  }: Props = $props();

  const busy = new SvelteSet<string>();

  function keyOf(id: string) {
    let key = keys.get(id);
    if (!key) {
      key = crypto.randomUUID();
      keys.set(id, key);
    }
    return key;
  }

  const resend = (row: SentInvitation) =>
    actionSubmit<{ resent: boolean }>({
      start: () => {
        if (busy.has(row.id)) return false;
        busy.add(row.id);
        return true;
      },
      onDone: () => {
        busy.delete(row.id);
        keys.delete(row.id); // the next click is a new form
        toast.success("Undangan dikirim ulang.");
        onResent();
      },
      onFailed: (text, code, status) => {
        busy.delete(row.id);
        if (isRefusal(status, code)) keys.delete(row.id);
        onFailed(text, code);
      },
    });

  /** The key goes into the field when the form leaves: nothing renders it. */
  const withKey = (row: SentInvitation) => {
    const submit = resend(row);
    return (input: Parameters<typeof submit>[0]) => {
      input.formData.set("key", keyOf(row.id));
      return submit(input);
    };
  };

  const columns: DataColumn<SentInvitation>[] = [
    { key: "email", header: "Email", cell: email },
    { key: "roles", header: "Peran", cell: roles },
    { key: "inviter", header: "Diundang oleh", cell: inviter },
    { key: "expires_at", header: "Berlaku sampai", cell: expires, numeric: true },
  ];
</script>

{#snippet email(row: SentInvitation)}
  <span class="block max-w-60 break-all whitespace-normal">{row.email}</span>
{/snippet}
{#snippet roles(row: SentInvitation)}
  <span class="block max-w-60 whitespace-normal">{roleNames(row.roles)}</span>
{/snippet}
{#snippet inviter(row: SentInvitation)}
  <span class="block max-w-60 break-words whitespace-normal">{row.inviter_name}</span>
{/snippet}
{#snippet expires(row: SentInvitation)}{formatDate(row.expires_at)}{/snippet}
{#snippet actions(row: SentInvitation)}
  {#if canWrite && reachable(row.roles, canHigh)}
    <div class="flex justify-end gap-2">
      <form
        method="POST"
        action="?/resend"
        {@attach fromAction(enhance<{ resent: boolean }, ActionFailure>, () => withKey(row))}
      >
        <input type="hidden" name="tenant_id" value={tenantId} />
        <input type="hidden" name="id" value={row.id} />
        <Button
          type="submit"
          variant="outline"
          size="sm"
          disabled={busy.has(row.id)}
          aria-label="Kirim ulang {row.email}"
        >
          Kirim ulang
        </Button>
      </form>
      <Button
        variant="outline"
        size="sm"
        aria-label="Tarik {row.email}"
        onclick={() => onWithdraw(row)}
      >
        Tarik
      </Button>
    </div>
  {/if}
{/snippet}
{#snippet empty()}
  <EmptyState title="Belum ada undangan." description="Undangan yang belum dijawab muncul di sini.">
    {#snippet action()}
      {#if canWrite}<Button variant="outline" onclick={onInvite}>Undang anggota</Button>{/if}
    {/snippet}
  </EmptyState>
{/snippet}

<DataTable label="Undangan" {rows} {columns} {empty} {actions} {refreshing} />
