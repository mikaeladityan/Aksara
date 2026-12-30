<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { PasswordInput } from "@aksara/ui/password-input";
  import { Button } from "@aksara/ui/ui/button";
  import { temporaryPassword } from "#lib/features/accounts/temporary-password.ts";

  type Props = { value: string; errors?: string[] };
  let { value = $bindable(), errors }: Props = $props();

  // The generated text is shown once beside the masked field, so the operator can read it.
  let generated = $state<string>();
  function generate() {
    generated = temporaryPassword();
    value = generated;
  }
</script>

<div class="flex flex-col gap-2">
  <Field
    label="Password sementara"
    required
    hint="Minimal 12 karakter. Serahkan langsung ke pemilik akun."
    {errors}
  >
    {#snippet children(control)}
      <PasswordInput {...control} name="password" autocomplete="new-password" bind:value />
    {/snippet}
  </Field>
  {#if generated && generated === value}
    <p class="rounded-md border border-border bg-muted p-2 font-mono text-sm break-all select-all">
      {generated}
    </p>
  {/if}
  <Button variant="outline" size="sm" class="self-start" onclick={generate}>Buat acak</Button>
</div>
