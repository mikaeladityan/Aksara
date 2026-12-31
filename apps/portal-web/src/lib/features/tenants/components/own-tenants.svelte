<script lang="ts">
  import { EmptyState } from "@aksara/ui/empty-state";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { formatDate } from "@aksara/web-core/format";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { enhance } from "$app/forms";
  import { actionSubmit, type ActionFailure } from "#lib/features/tenants/action-submit.ts";
  import { KIND_LABELS, roleNames } from "#lib/features/tenants/labels.ts";
  import type { OwnTenant } from "#lib/features/tenants/tenants.server.ts";
  import LoadFailed from "./load-failed.svelte";

  type Props = {
    rows: OwnTenant[] | undefined;
    failed: boolean;
    onRetry: () => void;
    onOpen: (id: string) => void;
    onCreate: () => void;
    onReopened: () => void;
    /** The list on screen is old: read it again. */
    onGone: () => void;
  };
  let { rows, failed, onRetry, onOpen, onCreate, onReopened, onGone }: Props = $props();

  // The row stays after the close: the dialog is still on screen then, with its title.
  let asked = $state.raw<OwnTenant>();
  let asking = $state(false);
  let busy = $state(false);
  let error = $state<string>();

  function ask(row: OwnTenant) {
    error = undefined;
    asked = row;
    asking = true;
  }

  const reopen = actionSubmit<{ reopened: boolean }>({
    start: () => {
      if (busy) return false;
      busy = true;
      error = undefined;
      return true;
    },
    onDone: () => {
      busy = false;
      asking = false;
      toast.success(`Lembaga “${asked?.name}” dibuka kembali.`);
      onReopened();
    },
    onFailed: (text) => {
      busy = false;
      error = text;
      onGone();
    },
  });
</script>

<section aria-labelledby="own" class="flex flex-col gap-3">
  <h2 id="own" class="text-base font-bold">Lembaga Anda</h2>
  {#if failed}
    <LoadFailed {onRetry} />
  {:else if !rows}
    <Skeleton class="h-16 w-full animate-in fade-in fill-mode-backwards delay-1000" />
  {:else if rows.length === 0}
    <div class="rounded-md border border-border bg-card">
      <EmptyState
        title="Belum ada Lembaga."
        description="Buat Lembaga untuk mulai bekerja bersama tim Anda."
      >
        {#snippet action()}
          <Button onclick={onCreate}>Buat Lembaga</Button>
        {/snippet}
      </EmptyState>
    </div>
  {:else}
    <ul class="flex flex-col divide-y divide-border rounded-md border border-border bg-card">
      {#each rows as row (row.id)}
        <li class="flex flex-col items-start gap-2 p-4 sm:flex-row sm:items-center">
          <div class="flex min-w-0 flex-1 flex-col">
            <p class="text-sm font-bold wrap-anywhere">{row.name}</p>
            <p class="text-sm text-muted-foreground">
              {#if row.status === "closed"}
                Ditutup, akan dihapus {row.delete_after ? formatDate(row.delete_after) : "nanti"}
              {:else}
                {KIND_LABELS[row.kind]} · {row.city} · {roleNames(row.roles)}
              {/if}
            </p>
          </div>
          {#if row.status === "open"}
            <Button
              variant="outline"
              size="sm"
              aria-label="Buka {row.name}"
              onclick={() => onOpen(row.id)}
            >
              Buka
            </Button>
          {:else if row.roles.includes("owner")}
            <Button
              variant="outline"
              size="sm"
              aria-label="Buka kembali {row.name}"
              onclick={() => ask(row)}
            >
              Buka kembali
            </Button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<AlertDialog.Root bind:open={asking}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Buka kembali {asked?.name}?</AlertDialog.Title>
      <AlertDialog.Description>
        Anggota bisa bekerja lagi. Undangan yang lama tetap berakhir.
      </AlertDialog.Description>
    </AlertDialog.Header>
    <FormAlert message={error} />
    <form
      method="POST"
      action="?/reopen"
      {@attach fromAction(enhance<{ reopened: boolean }, ActionFailure>, () => reopen)}
    >
      <input type="hidden" name="id" value={asked?.id} />
      <AlertDialog.Footer>
        <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
        <SubmitButton submitting={busy}>Buka kembali</SubmitButton>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
