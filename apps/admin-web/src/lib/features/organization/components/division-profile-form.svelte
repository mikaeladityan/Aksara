<script lang="ts">
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Input } from "@aksara/ui/ui/input";
  import { fromAction } from "svelte/attachments";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { actionForm } from "#lib/features/organization/action-form.ts";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import { updateDivisionForm } from "#lib/features/organization/schema.ts";
  import { parentChoices, pathOf } from "#lib/features/organization/tree.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this for one Division: the form keeps the version that it opened with (OR11).
  type Props = {
    data: SuperValidated<z.infer<typeof updateDivisionForm>, FormMessage>;
    division: ChartDivision;
    divisions: ChartDivision[];
    onFetch: () => Promise<ChartDivision | undefined>;
  };
  let { data, division, divisions, onFetch }: Props = $props();

  const values = ({ name, parent_id, version }: ChartDivision) => ({ name, parent_id, version });
  // svelte-ignore state_referenced_locally
  const opened = { id: division.id, values: values(division) };
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted, reset } = actionForm(
    { ...data, data: opened.values },
    { id: `rename-division-${opened.id}`, schema: updateDivisionForm, onDone: () => void load() },
  );

  const stale = $derived($message?.code === "stale_version");
  const changed = $derived(division.version !== $form.version);
  let asking = $state(false);

  export const isDirty = () => isTainted($tainted);

  async function load() {
    asking = false;
    const latest = await onFetch();
    // Without `data`: superforms keeps a field of `data` tainted.
    if (latest) reset({ newState: values(latest) });
  }

  function reload() {
    if (isTainted($tainted)) asking = true;
    else void load();
  }

  const path = (id: string) => pathOf(divisions, id).join(" / ");
  async function parents(text?: string) {
    const needle = text?.toLocaleLowerCase("id") ?? "";
    return parentChoices(divisions, opened.id)
      .map((row) => ({ id: row.id, label: path(row.id) }))
      .filter(({ label }) => label.toLocaleLowerCase("id").includes(needle));
  }
</script>

<form
  method="POST"
  action="?/saveDivision&id={opened.id}"
  {@attach fromAction(enhance)}
  class="flex flex-col gap-4"
>
  {#if changed && !stale}<StaleBanner onReload={reload} />{/if}
  <Field label="Nama" required errors={$errors.name}>
    {#snippet children(control)}
      <Input {...control} name="name" autocomplete="off" bind:value={$form.name} />
    {/snippet}
  </Field>
  <Field label="Induk" errors={$errors.parent_id}>
    {#snippet children(control)}
      <ReferenceCombobox
        {...control}
        local
        placeholder="Tanpa induk (divisi puncak)"
        emptyLabel="Tanpa induk (divisi puncak)"
        search={parents}
        selectedLabel={$form.parent_id ? path($form.parent_id) : undefined}
        bind:value={() => $form.parent_id ?? undefined, (next) => ($form.parent_id = next ?? null)}
      />
    {/snippet}
  </Field>
  <FormAlert
    message={$message?.type === "error" ? $message.text : undefined}
    onReload={stale ? reload : undefined}
  />
  <div class="flex justify-end">
    <SubmitButton variant="success" submitting={$submitting}>Simpan</SubmitButton>
  </div>
</form>

<DiscardDialog open={asking} onDiscard={load} onCancel={() => (asking = false)} />
