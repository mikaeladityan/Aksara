<script lang="ts">
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { tick } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import type { AccountDetail } from "#lib/features/accounts/accounts.server.ts";
  import { accountKeys } from "#lib/features/accounts/queries.ts";
  import { editAccountForm } from "#lib/features/accounts/schema.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this component when it opens, so each opening is a new form with its version.
  type Props = {
    data: SuperValidated<z.infer<typeof editAccountForm>, FormMessage>;
    account: AccountDetail;
    /** The record is gone: there is nothing to save. */
    gone: boolean;
    /** Reads the record again. */
    onFetch: () => Promise<AccountDetail | undefined>;
    onDone: () => void;
    onCancel: () => void;
  };
  let { data, account, gone, onFetch, onDone, onCancel }: Props = $props();
  const refresh = useRefresh();

  // svelte-ignore state_referenced_locally
  const opened = { name: account.name, email: account.email, version: account.version };

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted, reset } = superForm(
    { ...data, data: opened },
    {
      id: "edit",
      validators: zod4Client(editAccountForm),
      dataType: "json", // `version` stays a number
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: ({ form: result }) => {
        if (result.message?.code === "stale_version") {
          refresh(accountKeys.detail(account.id));
          return;
        }
        if (result.message?.type !== "success") return;
        if (result.message.code === "unchanged") toast.info(result.message.text);
        else toast.success(result.message.text);
        refresh(accountKeys.all);
        onDone();
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
        refresh(accountKeys.detail(account.id));
      },
    },
  );

  const stale = $derived($message?.code === "stale_version");
  // The form keeps the version it opened with until "Muat ulang".
  const changed = $derived(account.version !== $form.version);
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
    const latest = await onFetch();
    if (!latest) return;
    const values = { name: latest.name, email: latest.email, version: latest.version };
    // Without `data`: superforms keeps a field of `data` tainted.
    reset({ newState: values });
    await tick();
    nameInput?.focus();
  }
</script>

<form
  method="POST"
  action="?/edit"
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
    <Field label="Email" required errors={$errors.email}>
      {#snippet children(control)}
        <Input
          {...control}
          type="text"
          name="email"
          inputmode="email"
          autocomplete="off"
          bind:value={$form.email}
        />
      {/snippet}
    </Field>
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
