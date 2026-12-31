<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { PasswordInput } from "@aksara/ui/password-input";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Input } from "@aksara/ui/ui/input";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import GoogleButton from "#lib/features/auth/components/google-button.svelte";
  import { loginForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(loginForm),
    resetForm: false,
    invalidateAll: false,
  });
</script>

<svelte:head><title>Masuk · Aksara Portal</title></svelte:head>

<AuthCard heading="Masuk ke Aksara Portal">
  {#snippet notice()}
    <FormAlert tone={data.notice?.tone} message={data.notice?.text} />
  {/snippet}

  <GoogleButton action={resolve("login/google") + page.url.search} />

  <!-- No `novalidate`: superforms then skips its own check too. So no input has a native rule, such as
       type="email": the browser would show its own bubble instead of our text. -->
  <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
    <Field label="Email" required requiredMark={false} errors={$errors.email}>
      {#snippet children(control)}
        <Input
          {...control}
          type="text"
          inputmode="email"
          autocapitalize="off"
          spellcheck="false"
          name="email"
          autocomplete="username"
          placeholder="nama@email.com"
          bind:value={$form.email}
        />
      {/snippet}
    </Field>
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
    <SubmitButton submitting={$submitting}>Masuk</SubmitButton>
  </form>

  {#snippet footer()}
    <a class="underline" href={resolve("forgot-password")}>Lupa password?</a>
    <p>Belum punya akun? <a class="underline" href={resolve("register")}>Daftar</a></p>
  {/snippet}
</AuthCard>
