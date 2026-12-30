<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { PasswordInput } from "@aksara/ui/password-input";
  import { Input } from "@aksara/ui/ui/input";
  import type { SuperForm } from "sveltekit-superforms";
  import type { z } from "zod";
  import type { passwordForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Fields = SuperForm<z.infer<typeof passwordForm>, FormMessage>;
  type Props = {
    form: Fields["form"];
    errors: Fields["errors"];
    email: string;
    currentLabel: string;
  };
  let { form, errors, email, currentLabel }: Props = $props();
</script>

<!-- For a password manager: it saves the new password under this name. -->
<Input
  class="sr-only"
  type="email"
  autocomplete="username"
  value={email}
  tabindex={-1}
  aria-hidden="true"
  readonly
/>
<Field label={currentLabel} required errors={$errors.current_password}>
  {#snippet children(control)}
    <PasswordInput
      {...control}
      name="current_password"
      autocomplete="current-password"
      bind:value={$form.current_password}
    />
  {/snippet}
</Field>
<Field label="Password baru" required hint="Minimal 12 karakter." errors={$errors.new_password}>
  {#snippet children(control)}
    <PasswordInput
      {...control}
      name="new_password"
      autocomplete="new-password"
      bind:value={$form.new_password}
    />
  {/snippet}
</Field>
<Field label="Ulangi password baru" required errors={$errors.repeat_password}>
  {#snippet children(control)}
    <PasswordInput
      {...control}
      name="repeat_password"
      autocomplete="new-password"
      bind:value={$form.repeat_password}
    />
  {/snippet}
</Field>
