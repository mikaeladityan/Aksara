<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Input } from "@aksara/ui/ui/input";
  import { onMount } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import { resolve } from "$app/paths";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import DeadLink from "#lib/features/auth/components/dead-link.svelte";
  import PasswordPair from "#lib/features/auth/components/password-pair.svelte";
  import { confirmForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(confirmForm),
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

<svelte:head><title>Aktifkan akun · Aksara Portal</title></svelte:head>

<AuthCard heading="Satu langkah lagi" line={dead ? undefined : data.email}>
  {#if dead}
    <DeadLink href={resolve("register")} action="Daftar lagi" />
  {:else}
    <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
      <!-- For a password manager: it saves the new password under this name. -->
      <Input
        class="sr-only"
        type="email"
        autocomplete="username"
        value={data.email}
        tabindex={-1}
        aria-hidden="true"
        readonly
      />
      <Field label="Nama" required requiredMark={false} errors={$errors.name}>
        {#snippet children(control)}
          <Input {...control} name="name" autocomplete="name" bind:value={$form.name} />
        {/snippet}
      </Field>
      <PasswordPair
        bind:password={$form.password}
        bind:repeat={$form.repeat_password}
        errors={$errors}
        label="Password"
        repeatLabel="Ulangi password"
      />
      <FormAlert message={$message?.text} />
      <noscript>
        <p class="text-sm text-muted-foreground">Aktifkan JavaScript untuk menyimpan password.</p>
      </noscript>
      <SubmitButton submitting={$submitting} disabled={!ready}>
        Simpan dan aktifkan akun
      </SubmitButton>
    </form>
  {/if}
</AuthCard>
