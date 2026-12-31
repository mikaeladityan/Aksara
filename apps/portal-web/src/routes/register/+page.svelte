<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Input } from "@aksara/ui/ui/input";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import CheckEmail from "#lib/features/auth/components/check-email.svelte";
  import GoogleButton from "#lib/features/auth/components/google-button.svelte";
  import { registerForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(registerForm),
    resetForm: false,
    invalidateAll: false,
  });
</script>

<svelte:head><title>Daftar · Aksara Portal</title></svelte:head>

<AuthCard heading="Buat akun Aksara Portal">
  {#snippet notice()}
    {#if $message?.type !== "success"}
      <FormAlert tone={data.notice?.tone} message={data.notice?.text} />
    {/if}
  {/snippet}

  {#if $message?.type === "success"}
    <!-- The form keeps its values, so the email never goes into the URL (FS11). -->
    <CheckEmail email={$form.email} text={$message.text} onResend={() => ($message = undefined)} />
  {:else}
    <GoogleButton action={resolve("login/google") + page.url.search} />
    <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
      <Field label="Nama" required requiredMark={false} errors={$errors.name}>
        {#snippet children(control)}
          <Input {...control} name="name" autocomplete="name" bind:value={$form.name} />
        {/snippet}
      </Field>
      <Field label="Email" required requiredMark={false} errors={$errors.email}>
        {#snippet children(control)}
          <Input
            {...control}
            type="text"
            inputmode="email"
            autocapitalize="off"
            spellcheck="false"
            name="email"
            autocomplete="email"
            placeholder="nama@email.com"
            bind:value={$form.email}
          />
        {/snippet}
      </Field>
      <FormAlert message={$message?.text} />
      <SubmitButton submitting={$submitting}>Daftar</SubmitButton>
    </form>
  {/if}

  {#snippet footer()}
    <p>Sudah punya akun? <a class="underline" href={resolve("login")}>Masuk</a></p>
  {/snippet}
</AuthCard>
