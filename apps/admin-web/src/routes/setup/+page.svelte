<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import SignOutForm from "#lib/components/shell/sign-out-form.svelte";
  import { endSession } from "#lib/components/shell/sign-out.ts";
  import AuthCard from "#lib/features/auth/components/auth-card.svelte";
  import AuthenticatorStep from "#lib/features/auth/components/authenticator-step.svelte";
  import PasswordStep from "#lib/features/auth/components/password-step.svelte";
  import RecoveryCodes from "#lib/features/auth/components/recovery-codes.svelte";
  import { connectTabs } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  const STEPS = {
    password: { step: "Langkah 1 dari 3", heading: "Ganti password sementara Anda" },
    mfa: { step: "Langkah 2 dari 3", heading: "Aktifkan kode autentikator" },
    codes: { step: "Langkah 3 dari 3", heading: "Simpan kode pemulihan" },
  };
  const SIGN_OUT = "sign-out";

  let { data, form }: PageProps = $props();

  // As in the layout of the signed-in pages: another account or a sign-out in another tab loads this one again.
  let tabs: ReturnType<typeof connectTabs> | undefined;
  onMount(() => {
    tabs = connectTabs(data.queryClient, "admin", data.id);
    return tabs.close;
  });

  // Held here: the confirm answers them once, and no load can give them again.
  let confirmed = $state.raw<string[]>();
  const codes = $derived(confirmed ?? form?.recovery_codes);
  const view = $derived(codes || data.step === "done" ? STEPS.codes : STEPS[data.step]);
</script>

<svelte:head><title>{view.heading} · Aksara Admin</title></svelte:head>

<AuthCard heading={view.heading} step={view.step}>
  {#if codes}
    <!-- reason of the cast: safeRedirect gives a path of our own origin. -->
    <RecoveryCodes
      {codes}
      continueLabel="Lanjut ke Aksara Admin"
      onContinue={() => goto(resolve(data.target.slice(1) as ""))}
    />
  {:else if data.step === "password"}
    <PasswordStep data={data.form} email={data.email} target={data.target} signOutForm={SIGN_OUT} />
  {:else if data.step === "mfa"}
    <AuthenticatorStep
      data={data.form}
      target={data.target}
      signOutForm={SIGN_OUT}
      onCodes={(next) => (confirmed = next)}
      posted={form?.qr && form.secret ? { qr: form.qr, secret: form.secret } : undefined}
      postedError={form?.enrollError}
    />
  {:else}
    <Button href={data.target}>Lanjut ke Aksara Admin</Button>
  {/if}
</AuthCard>
<!-- Outside the card: an empty form in the column of the card adds a gap. -->
<SignOutForm id={SIGN_OUT} onSignedOut={() => endSession(data.queryClient, tabs)} />
