<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import NetworkIcon from "@lucide/svelte/icons/network";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import type { createDivisionForm } from "#lib/features/organization/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import DivisionCreateForm from "./division-create-form.svelte";

  type Props = {
    data: SuperValidated<z.infer<typeof createDivisionForm>, FormMessage>;
    open: boolean;
    /** No parent: a top Division. */
    parent?: { id: string; name: string };
    /** Below the sheet of a Divisi: that sheet asks once for both drafts. */
    nested?: boolean;
    onClose: () => void;
  };
  let { data, open, parent, nested = false, onClose }: Props = $props();
  let form = $state<ReturnType<typeof DivisionCreateForm>>();

  export const isDirty = () => open && (form?.isDirty() ?? false);
</script>

<FormSheet
  {open}
  title={parent ? "Tambah sub-divisi" : "Divisi puncak"}
  help={parent ? `Divisi baru di bawah ${parent.name}.` : "Divisi baru tanpa induk."}
  icon={NetworkIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <DivisionCreateForm
      bind:this={form}
      {data}
      parentId={parent?.id ?? null}
      onDone={onClose}
      onCancel={cancel}
    />
  {/snippet}
</FormSheet>
{#if !nested}<DraftGuard {isDirty} />{/if}
