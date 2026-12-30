<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import MedalIcon from "@lucide/svelte/icons/medal";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import PositionForm from "#lib/features/organization/components/position-form.svelte";
  import type { PositionRow } from "#lib/features/organization/organization.server.ts";

  type Props = {
    open: boolean;
    position?: PositionRow;
    latest?: PositionRow;
    gone?: boolean;
    onFetch?: () => Promise<PositionRow | undefined>;
    onClose: () => void;
  };
  let { open, position, latest, gone, onFetch, onClose }: Props = $props();
  let form = $state<ReturnType<typeof PositionForm>>();
</script>

<FormSheet
  {open}
  title={position ? "Ubah posisi" : "Posisi baru"}
  help="Posisi adalah jenjang dengan pangkat, dipakai oleh banyak Divisi."
  icon={MedalIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <PositionForm
      bind:this={form}
      {position}
      {latest}
      {gone}
      {onFetch}
      onDone={onClose}
      onCancel={cancel}
    />
  {/snippet}
</FormSheet>
<DraftGuard isDirty={() => open && (form?.isDirty() ?? false)} />
