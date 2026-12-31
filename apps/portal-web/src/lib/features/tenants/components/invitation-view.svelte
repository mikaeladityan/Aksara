<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { ObjectHeader } from "@aksara/ui/object-header";
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { formatDateTime } from "@aksara/web-core/format";
  import { fromAction } from "svelte/attachments";
  import { enhance } from "$app/forms";
  import { resolve } from "$app/paths";
  import { actionSubmit, type ActionFailure } from "#lib/features/tenants/action-submit.ts";
  import { KIND_LABELS, roleNames } from "#lib/features/tenants/labels.ts";
  import type { Invitation } from "#lib/features/tenants/tenants.server.ts";
  import LoadFailed from "./load-failed.svelte";

  type Props = {
    /** Null: ended, or of another account. */
    invitation: Invitation | null | undefined;
    failed: boolean;
    onRetry: () => void;
    onAnswered: (done: "accept" | "decline") => void;
    /** The invitation on screen is old: read it again. */
    onStale: () => void;
  };
  let { invitation, failed, onRetry, onAnswered, onStale }: Props = $props();

  let asking = $state(false);
  let busy = $state<"accept" | "decline">();
  let error = $state<string>();
  const STALE = ["invitation_ended", "not_found"];

  type Done = { done: "accept" | "decline" };
  const answer = (kind: "accept" | "decline") =>
    actionSubmit<Done>({
      start: () => {
        if (busy) return false;
        busy = kind;
        error = undefined;
        return true;
      },
      onDone: ({ done }) => {
        busy = undefined;
        asking = false;
        onAnswered(done);
      },
      onFailed: (text, code) => {
        busy = undefined;
        error = text;
        if (STALE.includes(code ?? "")) {
          asking = false;
          onStale();
        }
      },
    });
  const accept = answer("accept");
  const decline = answer("decline");
</script>

{#if invitation}
  <div class="flex w-full flex-col gap-5">
    <ObjectHeader backHref={resolve("")} backLabel="Kembali" title={invitation.tenant_name}>
      {#snippet badge()}
        <StatusBadge label="Belum diperiksa Tim Aksara" tone="warning" />
      {/snippet}
    </ObjectHeader>
    <dl
      class="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 rounded-md border border-border bg-card p-4 text-sm"
    >
      <dt class="text-muted-foreground">Jenis</dt>
      <dd>{KIND_LABELS[invitation.kind]}</dd>
      <dt class="text-muted-foreground">Kota</dt>
      <dd>{invitation.city}</dd>
      <dt class="text-muted-foreground">Diundang oleh</dt>
      <dd class="wrap-anywhere">{invitation.inviter_name}</dd>
      <dt class="text-muted-foreground">Peran</dt>
      <dd>{roleNames(invitation.roles)}</dd>
      <dt class="text-muted-foreground">Berlaku sampai</dt>
      <dd>{formatDateTime(invitation.expires_at)}</dd>
    </dl>
    <Alert variant="info" role="note">
      <AlertDescription>Terima hanya jika Anda mengenal pengundangnya.</AlertDescription>
    </Alert>
    <FormAlert message={asking ? undefined : error} />
    <div class="flex justify-end gap-2">
      <Button
        variant="outline"
        onclick={() => {
          error = undefined;
          asking = true;
        }}
      >
        Tolak
      </Button>
      <form
        method="POST"
        action="?/accept"
        {@attach fromAction(enhance<Done, ActionFailure>, () => accept)}
      >
        <SubmitButton submitting={busy === "accept"}>Terima undangan</SubmitButton>
      </form>
    </div>
  </div>

  <AlertDialog.Root bind:open={asking}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>Tolak undangan dari {invitation.tenant_name}?</AlertDialog.Title>
        <AlertDialog.Description>Undangan ini tidak bisa dipakai lagi.</AlertDialog.Description>
      </AlertDialog.Header>
      <FormAlert message={error} />
      <form
        method="POST"
        action="?/decline"
        {@attach fromAction(enhance<Done, ActionFailure>, () => decline)}
      >
        <AlertDialog.Footer>
          <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
          <SubmitButton variant="destructive" submitting={busy === "decline"}>
            Tolak undangan
          </SubmitButton>
        </AlertDialog.Footer>
      </form>
    </AlertDialog.Content>
  </AlertDialog.Root>
{:else if invitation === null}
  <div class="flex flex-col items-center gap-3 py-8 text-center">
    <h1 class="text-base font-bold">Undangan ini sudah tidak berlaku.</h1>
    <p class="text-sm text-muted-foreground">Minta undangan baru ke pengundang.</p>
    <Button variant="outline" href={resolve("")}>Ke beranda</Button>
  </div>
{:else}
  <div class="flex w-full flex-col gap-5">
    <h1 class="sr-only">Undangan</h1>
    {#if failed}
      <LoadFailed {onRetry} />
    {:else}
      <Skeleton class="h-40 w-full animate-in fade-in fill-mode-backwards delay-1000" />
    {/if}
  </div>
{/if}
