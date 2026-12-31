<script lang="ts">
  import type { Snippet } from "svelte";
  import { Input } from "#ui/components/ui/input/index.ts";
  import ReasonDialog from "./reason-dialog.svelte";

  type Props = {
    reasonError?: string;
    message?: string;
    submitting?: boolean;
    blocked?: boolean;
    onReload?: () => void;
    onClose?: () => void;
    onSubmit?: (data: Record<string, string>) => void;
    withFields?: boolean;
    min?: number;
    note?: string;
    title?: string;
    consequence?: string;
  };
  let {
    reasonError,
    message,
    submitting,
    blocked,
    onReload,
    onClose,
    onSubmit,
    withFields = false,
    min,
    note,
    title = "Tangguhkan akun Budi?",
    consequence = "Semua sesi berakhir dan akun tidak bisa masuk.",
  }: Props = $props();

  let open = $state(true);
  let reason = $state("");
</script>

{#snippet extra()}<Input aria-label="Versi" name="version" value="3" />{/snippet}

{#snippet form(body: Snippet)}
  <form
    onsubmit={(event) => {
      event.preventDefault();
      const data = new FormData(event.currentTarget);
      onSubmit?.(Object.fromEntries([...data].map(([key, value]) => [key, String(value)])));
    }}
  >
    {@render body()}
  </form>
{/snippet}

<ReasonDialog
  {open}
  bind:reason
  {form}
  {title}
  {consequence}
  verb="Tangguhkan"
  variant="destructive"
  fields={withFields ? extra : undefined}
  {reasonError}
  {min}
  {note}
  {message}
  {submitting}
  {blocked}
  {onReload}
  onClose={() => {
    open = false;
    onClose?.();
  }}
/>
