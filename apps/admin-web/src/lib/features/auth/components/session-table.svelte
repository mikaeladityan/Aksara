<script lang="ts">
  import { formatDateTime } from "@aksara/web-core/format";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Alert, AlertAction, AlertDescription } from "@aksara/ui/ui/alert";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import * as Table from "@aksara/ui/ui/table";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { enhance } from "$app/forms";
  import { endSessionSubmit } from "#lib/features/auth/end-session.ts";
  import type { SessionRow } from "#lib/features/auth/sessions.server.ts";

  type Props = {
    rows: SessionRow[] | undefined;
    failed: boolean;
    fetching: boolean;
    onRetry: () => void;
    onEnded: () => void;
  };
  let { rows, failed, fetching, onRetry, onEnded }: Props = $props();

  let asked = $state.raw<SessionRow>();
  let busy = $state(false);
  let endError = $state<string>();

  function ask(row: SessionRow) {
    endError = undefined;
    asked = row;
  }

  const end = endSessionSubmit({
    target: () => asked?.id,
    start: () => {
      if (busy) return false;
      busy = true;
      endError = undefined;
      return true;
    },
    onEnded: () => {
      busy = false;
      asked = undefined;
      toast.success("Sesi diakhiri.");
      onEnded();
    },
    onFailed: (text) => {
      busy = false;
      endError = text;
    },
    onChanged: () => onEnded(),
  });
</script>

{#if failed}
  <Alert variant="destructive" role="alert">
    <AlertDescription>Sesi belum bisa dimuat.</AlertDescription>
    <AlertAction>
      <Button variant="outline" size="sm" onclick={onRetry}>Coba lagi</Button>
    </AlertAction>
  </Alert>
{/if}

{#if rows || !failed}
  <Table.Root
    aria-label="Sesi aktif"
    containerProps={{ role: "region", "aria-label": "Daftar sesi, bisa digeser", tabindex: 0 }}
    aria-busy={fetching || undefined}
    class={[rows && fetching && "opacity-60"]}
  >
    <Table.Header>
      <Table.Row>
        <Table.Head class="text-[10px] uppercase">Perangkat</Table.Head>
        <Table.Head class="text-[10px] uppercase">Alamat IP</Table.Head>
        <Table.Head class="text-[10px] uppercase">Masuk</Table.Head>
        <Table.Head class="text-[10px] uppercase">Terakhir aktif</Table.Head>
        <Table.Head><span class="sr-only">Tindakan</span></Table.Head>
      </Table.Row>
    </Table.Header>
    <Table.Body>
      {#if rows}
        {#each rows as row (row.id)}
          <Table.Row>
            <Table.Cell class="font-bold">{row.device}</Table.Cell>
            <Table.Cell class="font-mono tabular-nums">{row.ip ?? "–"}</Table.Cell>
            <Table.Cell>{formatDateTime(row.created_at)}</Table.Cell>
            <Table.Cell>{formatDateTime(row.last_seen_at)}</Table.Cell>
            <Table.Cell class="text-right">
              {#if row.current}
                <StatusBadge label="Sesi ini" tone="info" />
              {:else}
                <Button
                  variant="outline"
                  size="sm"
                  aria-label="Akhiri sesi di {row.device}"
                  onclick={() => ask(row)}
                >
                  Akhiri
                </Button>
              {/if}
            </Table.Cell>
          </Table.Row>
        {/each}
      {:else}
        {#each { length: 3 }, index (index)}
          <Table.Row>
            <Table.Cell colspan={5}><Skeleton class="h-5 w-full" /></Table.Cell>
          </Table.Row>
        {/each}
      {/if}
    </Table.Body>
  </Table.Root>
{/if}

<AlertDialog.Root bind:open={() => asked !== undefined, (next) => !next && (asked = undefined)}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Akhiri sesi di {asked?.device}?</AlertDialog.Title>
      <AlertDialog.Description>Perangkat itu harus masuk lagi.</AlertDialog.Description>
    </AlertDialog.Header>
    <FormAlert message={endError} />
    <form
      method="POST"
      action="?/endSession"
      {@attach fromAction(enhance<{ ended: boolean }, { endError?: string }>, () => end)}
    >
      <AlertDialog.Footer>
        <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
        <SubmitButton variant="destructive" submitting={busy}>Akhiri sesi</SubmitButton>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
