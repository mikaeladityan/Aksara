<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { PasswordInput } from "@aksara/ui/password-input";

  type Props = {
    password: string;
    repeat: string;
    errors: { password?: string[]; repeat_password?: string[] };
    label: string;
    repeatLabel: string;
  };
  let {
    password = $bindable(),
    repeat = $bindable(),
    errors,
    label,
    repeatLabel,
  }: Props = $props();
</script>

<Field {label} required requiredMark={false} hint="Minimal 12 karakter." errors={errors.password}>
  {#snippet children(control)}
    <PasswordInput {...control} name="password" autocomplete="new-password" bind:value={password} />
  {/snippet}
</Field>
<Field label={repeatLabel} required requiredMark={false} errors={errors.repeat_password}>
  {#snippet children(control)}
    <PasswordInput
      {...control}
      name="repeat_password"
      autocomplete="new-password"
      bind:value={repeat}
    />
  {/snippet}
</Field>
