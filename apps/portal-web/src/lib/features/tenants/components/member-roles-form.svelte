<script lang="ts">
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { Textarea } from "@aksara/ui/ui/textarea";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import type { MemberRow } from "#lib/features/tenants/members.server.ts";
  import { changeRolesForm, changeRolesFrom } from "#lib/features/tenants/schema.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import RoleChoices from "./role-choices.svelte";

  // The sheet mounts this when it opens: the form keeps the Lembaga and the version that it opened with (AB12).
  type Props = {
    data: SuperValidated<z.infer<typeof changeRolesForm>, FormMessage>;
    tenantId: string;
    member: MemberRow;
    /** The member of the list as it is now. Another version means that it changed elsewhere (FD11). */
    latest: MemberRow | undefined;
    canHigh: boolean;
    /** Reads the member again. */
    onFetch: () => Promise<MemberRow | undefined>;
    onSaved: () => void;
    onStale: () => void;
    onGone: () => void;
    onCancel: () => void;
  };
  let {
    data,
    tenantId,
    member,
    latest,
    canHigh,
    onFetch,
    onSaved,
    onStale,
    onGone,
    onCancel,
  }: Props = $props();

  const values = (row: MemberRow, tenant_id: string) => ({
    tenant_id,
    id: row.id,
    roles: [...row.roles],
    reason: "",
    version: row.version,
  });
  // svelte-ignore state_referenced_locally
  const opened = values(member, tenantId);
  /** The roles that the form started from. "Muat ulang" takes the new ones. */
  let current: MemberRow["roles"] = [...opened.roles];

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted, reset } = superForm(
    { ...data, data: opened },
    {
      id: `member-roles-${opened.id}`,
      validators: zod4Client(changeRolesFrom(() => current)),
      dataType: "json", // the roles are a list, `version` stays a number
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: ({ form: result }) => {
        const code = result.message?.code;
        if (code === "stale_version") onStale();
        else if (isTenantGone(code)) onGone();
        if (result.message?.type !== "success") return;
        toast.success(result.message.text);
        onSaved();
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
      },
    },
  );

  const stale = $derived($message?.code === "stale_version");
  const changed = $derived(latest !== undefined && latest.version !== $form.version && !stale);
  let asking = $state(false);

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);

  async function load() {
    asking = false;
    const row = await onFetch();
    // Without `data`: superforms keeps a field of `data` tainted.
    if (!row) return;
    current = [...row.roles];
    reset({ newState: values(row, opened.tenant_id) });
  }

  function reload() {
    if (isTainted($tainted)) asking = true;
    else void load();
  }
</script>

<form
  method="POST"
  action="?/roles"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    {#if changed}<StaleBanner onReload={reload} />{/if}
    <RoleChoices {canHigh} errors={$errors.roles?._errors} bind:value={$form.roles} />
    <Field
      label="Alasan"
      required
      hint="5 sampai 500 karakter. Jangan tulis nama atau email."
      errors={$errors.reason}
    >
      {#snippet children(control)}
        <Textarea {...control} name="reason" maxlength={500} bind:value={$form.reason} />
      {/snippet}
    </Field>
    <FormAlert
      message={$message?.type === "error" ? $message.text : undefined}
      onReload={stale ? reload : undefined}
    />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton variant="success" submitting={$submitting}>Simpan</SubmitButton>
  </Sheet.Footer>
</form>

<DiscardDialog open={asking} onDiscard={load} onCancel={() => (asking = false)} />
