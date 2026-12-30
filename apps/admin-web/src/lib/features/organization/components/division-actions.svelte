<script lang="ts">
  import {
    deleteDivisionRefusal,
    hideRefusal,
    showRefusal,
  } from "#lib/features/organization/refusals.ts";
  import { organizationTexts } from "#lib/features/organization/messages.ts";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import RefusableButton from "./refusable-button.svelte";

  type Props = {
    division: ChartDivision;
    divisions: ChartDivision[];
    onAddBelow: () => void;
    onStatus: (kind: "hide" | "show") => void;
    onDelete: () => void;
  };
  let { division, divisions, onAddBelow, onStatus, onDelete }: Props = $props();
  const hidden = $derived(division.status === "inactive");
</script>

<div class="flex flex-col items-start gap-3">
  <RefusableButton
    refusal={division.is_system
      ? organizationTexts.system_record
      : hidden
        ? organizationTexts.inactive
        : undefined}
    onclick={onAddBelow}
  >
    Tambah sub-divisi
  </RefusableButton>
  {#if hidden}
    <RefusableButton refusal={showRefusal(divisions, division.id)} onclick={() => onStatus("show")}>
      Tampilkan lagi
    </RefusableButton>
  {:else}
    <RefusableButton refusal={hideRefusal(divisions, division.id)} onclick={() => onStatus("hide")}>
      Sembunyikan
    </RefusableButton>
  {/if}
  <RefusableButton
    variant="destructive"
    refusal={deleteDivisionRefusal(divisions, division.id)}
    onclick={onDelete}
  >
    Hapus
  </RefusableButton>
</div>
