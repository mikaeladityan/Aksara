<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import LifeBuoyIcon from "@lucide/svelte/icons/life-buoy";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import RecoveryCodes from "#lib/features/auth/components/recovery-codes.svelte";
  import RecoveryForm from "#lib/features/auth/components/recovery-form.svelte";
  import type { codeForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof codeForm>, FormMessage>;
    open: boolean;
    /** The new codes. The page holds them: they show once. */
    codes: string[] | undefined;
    onCodes: (codes: string[] | undefined) => void;
    onClose: () => void;
    onChanged: () => void;
  };
  let { data, open, codes, onCodes, onClose, onChanged }: Props = $props();

  let form = $state<ReturnType<typeof RecoveryForm>>();
  let shown = $state<ReturnType<typeof RecoveryCodes>>();

  // The codes show once. Until the check mark, a close only says what is missing.
  function intercept() {
    if (!codes) return false;
    shown?.proceed();
    return true;
  }
</script>

<FormSheet
  {open}
  title="Buat kode baru"
  help="Kode baru membuat semua kode lama tidak berlaku."
  icon={LifeBuoyIcon}
  isDirty={() => !codes && (form?.isDirty() ?? false)}
  {onClose}
  onClosed={() => onCodes(undefined)}
  {intercept}
>
  {#snippet children(cancel)}
    {#if codes}
      <div class="overflow-y-auto px-4 pb-4">
        <RecoveryCodes bind:this={shown} {codes} continueLabel="Selesai" onContinue={onClose} />
      </div>
    {:else}
      <RecoveryForm bind:this={form} {data} {onCodes} onCancel={cancel} {onChanged} />
    {/if}
  {/snippet}
</FormSheet>
