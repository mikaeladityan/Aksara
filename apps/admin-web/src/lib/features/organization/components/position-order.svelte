<script lang="ts">
  // The ranked card: the draft order, its save, and the question before the draft is left.
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { useQueryClient } from "@tanstack/svelte-query";
  import { tick } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { defaults, superForm } from "sveltekit-superforms";
  import { zod4, zod4Client } from "sveltekit-superforms/adapters";
  import PositionRowItem from "#lib/features/organization/components/position-row.svelte";
  import { guardDraft } from "#lib/draft-guard.svelte.ts";
  import type { PositionRow } from "#lib/features/organization/organization.server.ts";
  import { positionKeys } from "#lib/features/organization/queries.ts";
  import { moveRow, orderState } from "#lib/features/organization/rank.ts";
  import { positionOrderForm } from "#lib/features/organization/schema.ts";
  import { structureKeys } from "#lib/query/structure.ts";
  import { useRefresh } from "#lib/query/tabs.ts";

  type Props = {
    /** The normal Positions, by rank. */
    normal: PositionRow[];
    system: PositionRow[];
    writes: boolean;
    onEdit: (position: PositionRow) => void;
    onDelete: (position: PositionRow) => void;
  };
  let { normal, system, writes, onEdit, onDelete }: Props = $props();
  const uid = $props.id();
  const client = useQueryClient();
  const refresh = useRefresh();

  /** The rows as the person moved them, with the versions read when the draft began (OR7). */
  let draft = $state.raw<PositionRow[]>();
  const shown = $derived(draft ?? normal);
  const order = $derived(orderState(normal, draft));
  let announced = $state("");
  const guard = guardDraft(() => order.dirty);

  const { form, enhance, submitting, message } = superForm(
    defaults(zod4(positionOrderForm), { id: "order-positions" }),
    {
      id: "order-positions",
      validators: zod4Client(positionOrderForm),
      dataType: "json",
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: async ({ form: result }) => {
        if (result.message?.type !== "success") {
          if (result.message) refresh(...structureKeys);
          return;
        }
        toast.success(result.message.text);
        await client.refetchQueries({ queryKey: positionKeys.all });
        drop();
        refresh(...structureKeys);
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
        refresh(...structureKeys);
      },
    },
  );

  function drop() {
    draft = undefined;
    $message = undefined;
    announced = "";
  }

  async function reload() {
    drop();
    await client.refetchQueries({ queryKey: positionKeys.all });
  }

  async function press(position: PositionRow, step: -1 | 1) {
    const next = moveRow(shown, position.id, step);
    const rank = next.findIndex((row) => row.id === position.id) + 1;
    draft = orderState(normal, next).dirty ? next : undefined;
    $form.positions = next.map(({ id, version }) => ({ id, version }));
    announced = `${position.name} sekarang pangkat ${rank}`;
    await tick();
    document.getElementById(`${uid}-${step < 0 ? "up" : "down"}-${position.id}`)?.focus();
  }

  function discard() {
    drop();
    guard.leave();
  }
</script>

<section
  class="flex max-w-3xl flex-col gap-3 rounded-md border border-border bg-card p-4"
  aria-labelledby="{uid}-title"
>
  <div>
    <h2 id="{uid}-title" class="text-base font-bold">Urutan pangkat</h2>
    <p class="text-xs text-muted-foreground">
      Pangkat 1 paling tinggi. Satu Posisi bisa dipakai di banyak Divisi.
    </p>
  </div>
  {#if order.behind}<StaleBanner onReload={reload} />{/if}
  <p role="status" class="sr-only">{announced}</p>
  <ul class="flex flex-col gap-3">
    {#each shown as position, index (position.id)}
      <PositionRowItem
        {position}
        rank={index + 1}
        first={index === 0}
        last={index === shown.length - 1}
        upId="{uid}-up-{position.id}"
        downId="{uid}-down-{position.id}"
        {writes}
        onMove={(step) => press(position, step)}
        onEdit={() => onEdit(position)}
        onDelete={() => onDelete(position)}
      />
    {/each}
    {#each system as position (position.id)}
      <PositionRowItem {position} />
    {/each}
  </ul>
  <FormAlert
    message={$message?.type === "error" ? $message.text : undefined}
    onReload={$message?.code === "order_stale" ? reload : undefined}
  />
  {#if order.dirty}
    <form
      method="POST"
      action="?/orderPositions"
      {@attach fromAction(enhance)}
      class="flex justify-end gap-2"
    >
      <Button variant="outline" onclick={drop}>Batal</Button>
      <SubmitButton variant="success" submitting={$submitting}>Simpan urutan</SubmitButton>
    </form>
  {/if}
</section>

<DiscardDialog open={guard.asking} onDiscard={discard} onCancel={guard.stay} />
