<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import { inviteMemberForm } from "#lib/features/tenants/schema.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import RoleChoices from "./role-choices.svelte";

  // The sheet mounts this when it opens: each opening is a new form, a new key, and one Lembaga (FS09, AB12).
  type Props = {
    data: SuperValidated<z.infer<typeof inviteMemberForm>, FormMessage>;
    tenantId: string;
    canHigh: boolean;
    onInvited: () => void;
    onGone: () => void;
    /** "Periksa Data": reads the invitations again, after an answer got lost. */
    onCheck: () => void;
    onCancel: () => void;
  };
  let { data, tenantId, canHigh, onInvited, onGone, onCheck, onCancel }: Props = $props();

  // A lost answer is not a failure: the invitation can exist (DS-M07).
  const UNCERTAIN = ["timeout", "service_unavailable", "idempotency_in_progress"];
  let lost = $state(false);

  // svelte-ignore state_referenced_locally
  const opened = { tenant_id: tenantId, email: "", roles: [], key: crypto.randomUUID() };

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = superForm(
    { ...data, data: opened },
    {
      // Its own id: else Superforms fills the form from the empty form of the page data (L005).
      id: `invite-member-${opened.key}`,
      validators: zod4Client(inviteMemberForm),
      dataType: "json", // the roles are a list
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onSubmit: () => {
        lost = false;
      },
      onUpdated: ({ form: result }) => {
        const code = result.message?.code;
        lost = UNCERTAIN.includes(code ?? "");
        if (isTenantGone(code)) onGone();
        if (result.message?.type !== "success") return;
        toast.success(result.message.text);
        onInvited();
      },
      // No answer at all.
      onError: () => {
        lost = true;
      },
    },
  );

  // The key went before with other values. That first call can have sent the invitation, and no send with this key
  // passes again (DS-M07).
  const reused = $derived($message?.code === "idempotency_key_reused");

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);
</script>

<form
  method="POST"
  action="?/invite"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    <Field label="Email" required errors={$errors.email}>
      {#snippet children(control)}
        <Input
          {...control}
          name="email"
          type="text"
          inputmode="email"
          autocomplete="off"
          bind:value={$form.email}
        />
      {/snippet}
    </Field>
    <RoleChoices {canHigh} errors={$errors.roles?._errors} bind:value={$form.roles} />
    {#if lost || reused}
      <Alert variant="info" role="status">
        <AlertDescription>
          <p class="font-bold">Status pengiriman belum pasti</p>
          <p>
            {reused
              ? "Undangan pertama mungkin sudah terkirim. Periksa daftar undangan."
              : "Kirim ulang, atau periksa daftar undangan dulu."}
          </p>
          <Button variant="outline" size="sm" class="mt-2 flex text-foreground" onclick={onCheck}>
            Periksa Data
          </Button>
        </AlertDescription>
      </Alert>
    {:else}
      <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
    {/if}
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    {#if !reused}
      <SubmitButton variant="success" submitting={$submitting}>
        {lost ? "Kirim Ulang" : "Kirim undangan"}
      </SubmitButton>
    {/if}
  </Sheet.Footer>
</form>
