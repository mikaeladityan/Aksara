<script lang="ts">
  import CopyIcon from "@lucide/svelte/icons/copy";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import { applyAction, enhance as enhanceAction, type SubmitFunction } from "$app/forms";
  import { actionUrl } from "#lib/features/auth/redirect.ts";
  import { codeForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Enrollment = { qr: { size: number; path: string }; secret: string };
  type Props = {
    data: SuperValidated<z.infer<typeof codeForm>, FormMessage>;
    target: string;
    signOutForm: string;
    onCodes: (codes: string[]) => void;
    /** The answer of the enroll action when the browser ran without JavaScript. */
    posted?: Enrollment;
    postedError?: string;
  };
  let { data, target, signOutForm, onCodes, posted, postedError }: Props = $props();

  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data, {
    validators: zod4Client(codeForm),
    resetForm: false,
    invalidateAll: false,
    onResult({ result }) {
      if (result.type === "success" && result.data?.recovery_codes) {
        onCodes(result.data.recovery_codes);
      }
    },
  });

  // The secret lives here, so a wrong code does not take the QR code away.
  // svelte-ignore state_referenced_locally
  let enrollment = $state.raw(posted);
  // svelte-ignore state_referenced_locally
  let enrollError = $state(postedError);
  let enrolling = $state(false);
  let copyError = $state<string>();

  const stale = $derived($message?.code === "mfa_not_started");
  const shown = $derived(stale ? undefined : enrollment);
  // Without JavaScript the answer of a wrong code has no QR code, and the field must stay.
  const codeStep = $derived(!stale && Boolean(enrollment || $errors.code || $message));

  const enroll: SubmitFunction<Enrollment, { enrollError: string }> = ({ cancel }) => {
    if (enrolling) return cancel();
    enrolling = true;
    enrollError = undefined;
    return async ({ result }) => {
      enrolling = false;
      if (result.type === "success" && result.data) {
        enrollment = result.data;
        $message = undefined;
      } else if (result.type === "failure") {
        enrollError = result.data?.enrollError;
      } else {
        await applyAction(result);
      }
    };
  };

  async function copy(secret: string) {
    copyError = undefined;
    try {
      await navigator.clipboard.writeText(secret);
      toast.success("Kunci disalin.");
    } catch {
      copyError = "Browser menolak menyalin. Salin kunci secara manual.";
    }
  }
</script>

{#if !codeStep}
  <form
    method="POST"
    action={actionUrl("enroll", target)}
    {@attach fromAction(enhanceAction<Enrollment, { enrollError: string }>, () => enroll)}
    class="flex flex-col gap-4"
  >
    <p class="text-sm">
      Pasang aplikasi autentikator di HP Anda, misalnya Google Authenticator atau Microsoft
      Authenticator.
    </p>
    <FormAlert message={stale ? $message?.text : enrollError} />
    <div class="flex items-center justify-between gap-2">
      <Button variant="ghost" type="submit" form={signOutForm}>Keluar</Button>
      <SubmitButton submitting={enrolling}>Tampilkan kode QR</SubmitButton>
    </div>
  </form>
{:else}
  {#if shown}
    <p class="text-sm">Pindai kode QR ini dengan aplikasi autentikator</p>
    <svg
      role="img"
      aria-label="Kode QR untuk aplikasi autentikator"
      viewBox="0 0 {shown.qr.size} {shown.qr.size}"
      shape-rendering="crispEdges"
      class="mx-auto size-48"
    >
      <rect width={shown.qr.size} height={shown.qr.size} class="fill-qr-background" />
      <path d={shown.qr.path} class="fill-qr-foreground" />
    </svg>
    <details class="text-sm">
      <summary class="cursor-pointer rounded-md text-center underline underline-offset-4">
        Tidak bisa memindai? Tampilkan kunci
      </summary>
      <div class="mt-2 flex flex-col items-center gap-2">
        <p class="font-mono break-all">{shown.secret.match(/.{1,4}/g)?.join(" ")}</p>
        <Button variant="outline" size="sm" onclick={() => copy(shown.secret)}>
          <CopyIcon aria-hidden="true" />Salin
        </Button>
        <FormAlert message={copyError} />
      </div>
    </details>
  {/if}
  <form
    method="POST"
    action={actionUrl("confirm", target)}
    {@attach fromAction(enhance)}
    class="flex flex-col gap-4"
  >
    <Field label="Kode 6 digit" required requiredMark={false} errors={$errors.code}>
      {#snippet children(control)}
        <Input
          {...control}
          type="text"
          name="code"
          inputmode="numeric"
          autocomplete="one-time-code"
          bind:value={$form.code}
        />
      {/snippet}
    </Field>
    <FormAlert message={$message?.text} />
    <div class="flex items-center justify-between gap-2">
      <Button variant="ghost" type="submit" form={signOutForm}>Keluar</Button>
      <SubmitButton submitting={$submitting}>Aktifkan</SubmitButton>
    </div>
  </form>
{/if}
