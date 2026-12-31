<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { onMount } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { resolve } from "$app/paths";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import DeadLink from "#lib/features/auth/components/dead-link.svelte";
  import PasswordPair from "#lib/features/auth/components/password-pair.svelte";
  import { resetForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(resetForm),
    resetForm: false,
    invalidateAll: false,
  });
  const dead = $derived(data.dead || $message?.code === "link_invalid");

  // A native post from this page carries `Origin: null` (`Referrer-Policy: no-referrer`), and the
  // server refuses it. So the form waits for the script, which posts with `fetch`.
  let ready = $state(false);
  onMount(() => {
    ready = true;
  });
</script>

<svelte:head><title>Buat password baru · Aksara Portal</title></svelte:head>

<AuthCard heading="Buat password baru">
  {#if dead}
    <DeadLink href={resolve("forgot-password")} action="Minta tautan baru" />
  {:else}
    <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
      <PasswordPair
        bind:password={$form.password}
        bind:repeat={$form.repeat_password}
        errors={$errors}
        label="Password baru"
        repeatLabel="Ulangi password baru"
      />
      <FormAlert message={$message?.text} />
      <noscript>
        <p class="text-sm text-muted-foreground">Aktifkan JavaScript untuk menyimpan password.</p>
      </noscript>
      <SubmitButton submitting={$submitting} disabled={!ready}>Simpan password</SubmitButton>
    </form>
  {/if}
</AuthCard>
