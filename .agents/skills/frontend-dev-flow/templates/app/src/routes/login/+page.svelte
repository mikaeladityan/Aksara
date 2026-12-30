<script lang="ts">
  import { fromAction } from "svelte/attachments";
  import { superForm } from "sveltekit-superforms";
  import Alert from "#ui/alert.svelte";
  import Button from "#ui/button.svelte";
  import Field from "#ui/field.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data.form, {
    invalidateAll: false,
  });
</script>

<svelte:head><title>Masuk · Aksara Admin</title></svelte:head>
<main class="mx-auto flex max-w-sm flex-col gap-4 p-8">
  <h1 class="text-2xl font-bold">Masuk</h1>
  <form method="POST" {@attach fromAction(enhance)} class="flex flex-col gap-4">
    <Field
      label="Email"
      name="email"
      type="email"
      autocomplete="username"
      bind:value={$form.email}
      errors={$errors.email}
      required
    />
    <Field
      label="Kata sandi"
      name="password"
      type="password"
      autocomplete="current-password"
      bind:value={$form.password}
      errors={$errors.password}
      required
    />
    {#if $message}<Alert tone="error" role="alert">{$message.text}</Alert>{/if}
    <Button type="submit" disabled={$submitting}>Masuk</Button>
  </form>
</main>
