<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import PencilIcon from "@lucide/svelte/icons/pencil";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import type { AccountDetail } from "#lib/features/accounts/accounts.server.ts";
  import AccountEditForm from "#lib/features/accounts/components/account-edit-form.svelte";
  import type { editAccountForm } from "#lib/features/accounts/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof editAccountForm>, FormMessage>;
    account: AccountDetail;
    gone: boolean;
    open: boolean;
    onFetch: () => Promise<AccountDetail | undefined>;
    onClose: () => void;
  };
  let { data, account, gone, open, onFetch, onClose }: Props = $props();
  let form = $state<ReturnType<typeof AccountEditForm>>();
</script>

<FormSheet
  {open}
  title="Ubah nama dan email"
  help="Nama dan email yang dipakai akun ini."
  icon={PencilIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <AccountEditForm
      bind:this={form}
      {data}
      {account}
      {gone}
      {onFetch}
      onDone={onClose}
      onCancel={cancel}
    />
  {/snippet}
</FormSheet>
<DraftGuard isDirty={() => open && (form?.isDirty() ?? false)} />
