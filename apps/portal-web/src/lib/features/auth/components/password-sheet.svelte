<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import KeyRoundIcon from "@lucide/svelte/icons/key-round";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import PasswordForm from "#lib/features/auth/components/password-form.svelte";
  import type { changePasswordForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof changePasswordForm>, FormMessage>;
    email: string;
    open: boolean;
    onClose: () => void;
    onChanged: () => void;
  };
  let { data, email, open, onClose, onChanged }: Props = $props();
  let form = $state<ReturnType<typeof PasswordForm>>();
</script>

<FormSheet
  {open}
  title="Ganti password"
  help="Mengganti password mengakhiri sesi Anda di perangkat lain."
  icon={KeyRoundIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <PasswordForm bind:this={form} {data} {email} onDone={onClose} onCancel={cancel} {onChanged} />
  {/snippet}
</FormSheet>
<DraftGuard isDirty={() => open && (form?.isDirty() ?? false)} />
