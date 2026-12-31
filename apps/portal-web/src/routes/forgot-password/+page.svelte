<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Input } from "@aksara/ui/ui/input";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { resolve } from "$app/paths";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import CheckEmail from "#lib/features/auth/components/check-email.svelte";
  import { forgotForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(forgotForm),
    resetForm: false,
    invalidateAll: false,
  });
</script>

<svelte:head><title>Lupa password · Aksara Portal</title></svelte:head>

<AuthCard heading="Lupa password" line="Kami kirim tautan ke email Anda jika akunnya ada.">
  {#if $message?.type === "success"}
    <!-- The form keeps its values, so the email never goes into the URL (FS11). -->
    <CheckEmail email={$form.email} text={$message.text} onResend={() => ($message = undefined)} />
  {:else}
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
      <FormAlert message={$message?.text} />
      <SubmitButton submitting={$submitting}>Kirim tautan</SubmitButton>
    </form>
  {/if}

  {#snippet footer()}
    <a class="underline" href={resolve("login")}>Kembali ke halaman masuk</a>
  {/snippet}
</AuthCard>
