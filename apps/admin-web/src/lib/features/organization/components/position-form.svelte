<script lang="ts">
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import { Label } from "@aksara/ui/ui/label";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { Switch } from "@aksara/ui/ui/switch";
  import { tick } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { defaults, superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4, zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import type { PositionRow } from "#lib/features/organization/organization.server.ts";
  import { editPositionForm, positionForm } from "#lib/features/organization/schema.ts";
  import { structureKeys } from "#lib/query/structure.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this component when it opens, so each opening is a new form with its version.
  type Props = {
    /** Nothing: a new Position. */
    position?: PositionRow;
    /** The same row as the list holds now; gone when it was deleted. */
    latest?: PositionRow;
    gone?: boolean;
    onFetch?: () => Promise<PositionRow | undefined>;
    onDone: () => void;
    onCancel: () => void;
  };
  let { position, latest, gone = false, onFetch, onDone, onCancel }: Props = $props();
  const refresh = useRefresh();
  const uid = $props.id();

  // svelte-ignore state_referenced_locally
  const edit = position;
  type Values = { id?: string; name: string; is_cross_division: boolean; version?: number };
  const start: Values = edit
    ? {
        id: edit.id,
        name: edit.name,
        is_cross_division: edit.is_cross_division,
        version: edit.version,
      }
    : { name: "", is_cross_division: false };
  const schema = edit ? editPositionForm : positionForm;
  const formId = edit ? `edit-position-${edit.id}` : "create-position";

  const { form, errors, enhance, submitting, message, tainted, isTainted, reset } = superForm(
    // reason: the two forms share the fields of `Values`; the schema is the one of the action
    { ...defaults(zod4(positionForm), { id: formId }), data: start } as SuperValidated<
      Values,
      FormMessage
    >,
    {
      id: formId,
      validators: zod4Client(schema as z.ZodType<Values, Values>),
      dataType: "json", // `version` stays a number
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: ({ form: result }) => {
        if (result.message?.code === "stale_version") {
          refresh(...structureKeys);
          return;
        }
        if (result.message?.type !== "success") return;
        toast.success(result.message.text);
        refresh(...structureKeys);
        onDone();
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
        // A dead session: the read of the list then goes to the sign-in.
        refresh(...structureKeys);
      },
    },
  );

  const stale = $derived($message?.code === "stale_version");
  const changed = $derived(latest !== undefined && latest.version !== $form.version && !!edit);
  let asking = $state(false);
  let nameInput = $state<HTMLInputElement | null>(null);

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);

  function reload() {
    if (isTainted($tainted)) asking = true;
    else void load();
  }

  async function load() {
    asking = false;
    const row = await onFetch?.();
    if (!row) return;
    // Without `data`: superforms keeps a field of `data` tainted.
    reset({
      newState: {
        id: row.id,
        name: row.name,
        is_cross_division: row.is_cross_division,
        version: row.version,
      },
    });
    await tick();
    nameInput?.focus();
  }
</script>

<form
  method="POST"
  action="?/{edit ? 'updatePosition' : 'createPosition'}"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    {#if gone}
      <StaleBanner gone onReload={reload} />
    {:else if changed && !stale}
      <StaleBanner onReload={reload} />
    {/if}
    <Field label="Nama" required errors={$errors.name}>
      {#snippet children(control)}
        <Input
          {...control}
          bind:ref={nameInput}
          name="name"
          autocomplete="off"
          bind:value={$form.name}
        />
      {/snippet}
    </Field>
    <div class="flex items-start justify-between gap-3">
      <div class="flex flex-col gap-0.5">
        <Label for="{uid}-cross">Lintas divisi</Label>
        <p id="{uid}-cross-help" class="text-xs text-muted-foreground">
          Posisi ini bekerja untuk lebih dari satu divisi.
        </p>
      </div>
      <Switch
        id="{uid}-cross"
        aria-describedby="{uid}-cross-help"
        bind:checked={$form.is_cross_division}
      />
    </div>
    <FormAlert
      message={$message?.type === "error" ? $message.text : undefined}
      onReload={stale ? reload : undefined}
    />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    {#if !gone}<SubmitButton variant="success" submitting={$submitting}>Simpan</SubmitButton>{/if}
  </Sheet.Footer>
</form>

<DiscardDialog open={asking} onDiscard={load} onCancel={() => (asking = false)} />
