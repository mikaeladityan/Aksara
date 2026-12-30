<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import UserIcon from "@lucide/svelte/icons/user";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import AccountCreateForm, {
    type Created,
  } from "#lib/features/accounts/components/account-create-form.svelte";
  import type { createAccountForm } from "#lib/features/accounts/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof createAccountForm>, FormMessage>;
    open: boolean;
    onClose: () => void;
    onClosed: () => void;
    onCreated: (created: Created) => void;
  };
  let { data, open, onClose, onClosed, onCreated }: Props = $props();
  let form = $state<ReturnType<typeof AccountCreateForm>>();
</script>

<FormSheet
  {open}
  title="Akun baru"
  help="Akun wajib ganti password dan memasang MFA saat pertama masuk."
  icon={UserIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
  {onClosed}
>
  {#snippet children(cancel)}
    <AccountCreateForm bind:this={form} {data} {onCreated} onCancel={cancel} />
  {/snippet}
</FormSheet>
<DraftGuard isDirty={() => open && (form?.isDirty() ?? false)} />
