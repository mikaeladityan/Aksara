<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import { deleteDivisionRefusal, showRefusal } from "#lib/features/organization/refusals.ts";
  import type { confirmForm, reasonForm } from "#lib/features/organization/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import ConfirmDialog from "./confirm-dialog.svelte";
  import RefusableButton from "./refusable-button.svelte";
  import StatusDialog from "./status-dialog.svelte";

  type Props = {
    divisions: ChartDivision[];
    reasonData: SuperValidated<z.infer<typeof reasonForm>, FormMessage>;
    confirmData: SuperValidated<z.infer<typeof confirmForm>, FormMessage>;
  };
  let { divisions, reasonData, confirmData }: Props = $props();

  const hidden = $derived(
    divisions
      .filter((division) => division.status === "inactive")
      .toSorted((a, b) => a.name.localeCompare(b.name, "id")),
  );
  let open = $state(false);
  let showing = $state.raw<ChartDivision>();
  let deleting = $state.raw<ChartDivision>();
</script>

{#if hidden.length}
  <section class="flex flex-col gap-2 rounded-md border border-border bg-card p-3">
    <Button
      variant="ghost"
      size="sm"
      class="self-start"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      {#if open}
        <ChevronDownIcon aria-hidden="true" />
      {:else}
        <ChevronRightIcon aria-hidden="true" />
      {/if}
      Divisi tersembunyi ({hidden.length})
    </Button>
    {#if open}
      <ul class="flex flex-col divide-y divide-border">
        {#each hidden as division (division.id)}
          <li class="flex flex-wrap items-start justify-between gap-3 py-2">
            <span class="text-sm [overflow-wrap:anywhere]">{division.name}</span>
            <span class="flex flex-wrap items-start gap-2">
              <RefusableButton
                refusal={showRefusal(divisions, division.id)}
                onclick={() => (showing = division)}
              >
                Tampilkan lagi<span class="sr-only"> {division.name}</span>
              </RefusableButton>
              <RefusableButton
                refusal={deleteDivisionRefusal(divisions, division.id)}
                onclick={() => (deleting = division)}
              >
                Hapus<span class="sr-only"> {division.name}</span>
              </RefusableButton>
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}
{#if showing}
  <StatusDialog
    kind="show"
    data={reasonData}
    division={showing}
    onClose={() => (showing = undefined)}
  />
{/if}
{#if deleting}
  <ConfirmDialog
    data={confirmData}
    formId="delete-division"
    action="?/deleteDivision&id={deleting.id}"
    title="Hapus divisi {deleting.name}?"
    consequence="Divisi dihapus permanen."
    verb="Hapus"
    onClose={() => (deleting = undefined)}
    onDone={() => (deleting = undefined)}
  />
{/if}
