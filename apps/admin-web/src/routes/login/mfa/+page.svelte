<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import { onMount, tick } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import { codeForm } from "#lib/features/auth/schema.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    validators: zod4Client(codeForm),
    resetForm: false,
    invalidateAll: false,
  });

  let recovery = $state(false);
  // Without JavaScript the switch does nothing, so it shows only after the start. The keyboard hint follows it:
  // a numeric keypad could not type a recovery code.
  let ready = $state(false);
  onMount(() => {
    ready = true;
  });
  let input = $state<HTMLInputElement | null>(null);

  async function switchMode() {
    recovery = !recovery;
    $form.code = "";
    await tick();
    input?.focus();
  }
</script>

<svelte:head><title>Verifikasi kode · Aksara Admin</title></svelte:head>

<AuthCard
  heading="Verifikasi dua langkah"
  line={recovery
    ? "Ketik salah satu kode pemulihan Anda."
    : "Buka aplikasi autentikator, lalu ketik kode 6 digit."}
>
  <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
    <Field
      label={recovery ? "Kode pemulihan" : "Kode 6 digit"}
      required
      requiredMark={false}
      errors={$errors.code}
    >
      {#snippet children(control)}
        <Input
          {...control}
          bind:ref={input}
          type="text"
          name="code"
          inputmode={ready ? (recovery ? "text" : "numeric") : undefined}
          autocomplete={recovery ? "off" : "one-time-code"}
          bind:value={$form.code}
        />
      {/snippet}
    </Field>
    <FormAlert message={$message?.text} />
    <SubmitButton submitting={$submitting}>Verifikasi</SubmitButton>
  </form>

  {#snippet footer()}
    {#if ready}
      <Button variant="link" onclick={switchMode}>
        {recovery ? "Pakai kode aplikasi" : "Pakai kode pemulihan"}
      </Button>
    {/if}
    <Button variant="link" href={data.back}>Kembali ke halaman masuk</Button>
  {/snippet}
</AuthCard>
