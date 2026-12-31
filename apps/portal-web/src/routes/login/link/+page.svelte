<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { PasswordInput } from "@aksara/ui/password-input";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { resolve } from "$app/paths";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import { linkForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(linkForm),
    resetForm: false,
    invalidateAll: false,
  });
</script>

<svelte:head><title>Hubungkan Google · Aksara Portal</title></svelte:head>

<AuthCard heading="Hubungkan Google">
  <p class="text-sm break-words">
    <span class="font-bold">{data.email}</span> sudah punya akun Aksara. Masukkan password sekali untuk
    menghubungkannya.
  </p>
  <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
    <Field label="Password" required requiredMark={false} errors={$errors.password}>
      {#snippet children(control)}
        <PasswordInput
          {...control}
          name="password"
          autocomplete="current-password"
          bind:value={$form.password}
        />
      {/snippet}
    </Field>
    <FormAlert message={$message?.text} />
    <SubmitButton submitting={$submitting}>Hubungkan dan masuk</SubmitButton>
  </form>

  {#snippet footer()}
    <a class="underline" href={resolve("forgot-password")}>Lupa password?</a>
    <a class="underline" href={resolve("login")}>Kembali ke halaman masuk</a>
  {/snippet}
</AuthCard>
