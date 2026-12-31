<script lang="ts" module>
  export const REASON_MIN = 3;
  export const REASON_MAX = 500;
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { Field } from "#ui/components/field/index.ts";
  import { FormAlert } from "#ui/components/form-alert/index.ts";
  import { SubmitButton } from "#ui/components/submit-button/index.ts";
  import * as AlertDialog from "#ui/components/ui/alert-dialog/index.ts";
  import { Textarea } from "#ui/components/ui/textarea/index.ts";

  type Props = {
    open: boolean;
    title: string;
    consequence: string;
    verb: string;
    variant?: "destructive" | "warning" | "default";
    reason: string;
    reasonError?: string;
    /** The minimum of this reason; the hint says it. The caller's schema checks it. */
    min?: number;
    /** A second sentence under the field. */
    note?: string;
    // The caller wraps the whole body in its own <form use:enhance>, so Superforms sees every field.
    form: Snippet<[body: Snippet]>;
    fields?: Snippet;
    message?: string;
    submitting?: boolean;
    blocked?: boolean;
    onReload?: () => void;
    onClose: () => void;
  };
  let {
    open,
    title,
    consequence,
    verb,
    variant = "default",
    reason = $bindable(""),
    reasonError,
    min = REASON_MIN,
    note,
    form,
    fields,
    message,
    submitting = false,
    blocked = false,
    onReload,
    onClose,
  }: Props = $props();
</script>

{#snippet body()}
  <div class="flex flex-col gap-4">
    {@render fields?.()}
    <Field
      label="Alasan"
      required
      hint="{min} sampai {REASON_MAX} karakter.{note ? ` ${note}` : ''}"
      errors={reasonError ? [reasonError] : undefined}
    >
      {#snippet children(control)}
        <Textarea {...control} name="reason" maxlength={REASON_MAX} bind:value={reason} />
      {/snippet}
    </Field>
    <FormAlert {message} {onReload} />
    <AlertDialog.Footer>
      <AlertDialog.Cancel type="button">Batal</AlertDialog.Cancel>
      <SubmitButton {variant} {submitting} disabled={blocked}>{verb}</SubmitButton>
    </AlertDialog.Footer>
  </div>
{/snippet}

<AlertDialog.Root bind:open={() => open, (next) => next || onClose()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{title}</AlertDialog.Title>
      <AlertDialog.Description>{consequence}</AlertDialog.Description>
    </AlertDialog.Header>
    {@render form(body)}
  </AlertDialog.Content>
</AlertDialog.Root>
