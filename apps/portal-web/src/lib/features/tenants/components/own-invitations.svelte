<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { resolve } from "$app/paths";
  import { roleNames } from "#lib/features/tenants/labels.ts";
  import type { InvitationRow } from "#lib/features/tenants/tenants.server.ts";
  import LoadFailed from "./load-failed.svelte";

  type Props = {
    rows: InvitationRow[] | undefined;
    failed: boolean;
    onRetry: () => void;
  };
  let { rows, failed, onRetry }: Props = $props();
</script>

<!-- Without an invitation the region does not show (ui.md → States). -->
{#if failed || (rows && rows.length > 0)}
  <section aria-labelledby="invitations" class="flex flex-col gap-3">
    <h2 id="invitations" class="text-base font-bold">Undangan untuk Anda</h2>
    {#if failed}
      <LoadFailed {onRetry} />
    {:else}
      <ul class="flex flex-col divide-y divide-border rounded-md border border-border bg-card">
        {#each rows ?? [] as row (row.id)}
          <li class="flex flex-col items-start gap-2 p-4 sm:flex-row sm:items-center">
            <p class="min-w-0 flex-1 text-sm wrap-anywhere">
              {roleNames(row.roles)} di {row.tenant_name}, sisa {row.days_left} hari
            </p>
            <Button
              variant="outline"
              size="sm"
              href={resolve(`invitations/${row.id}` as "")}
              aria-label="Lihat undangan dari {row.tenant_name}"
            >
              Lihat undangan
            </Button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}
