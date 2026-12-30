<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import { cn } from "@aksara/ui/utils";
  import { permissionText, changeChips } from "#lib/features/organization/permission-draft.ts";

  type Props = {
    stored: readonly string[];
    draft: readonly string[];
    /** Keys that a write key added by itself. */
    added: readonly string[];
    reason: string;
    errors?: string[];
    submitting: boolean;
    /** There is nothing to save, or the record is gone. */
    blocked: boolean;
    onCancel: () => void;
  };
  let {
    stored,
    draft,
    added,
    reason = $bindable(),
    errors,
    submitting,
    blocked,
    onCancel,
  }: Props = $props();

  const chips = $derived(changeChips(stored, draft));
  const automatic = $derived(added.filter((key) => draft.includes(key) && !stored.includes(key)));
</script>

<div class="flex max-h-20 flex-wrap items-center gap-2 overflow-y-auto">
  <span class="text-[10px] font-black text-muted-foreground uppercase">Perubahan</span>
  {#each chips as chip (chip.key)}
    <span
      class={cn(
        "rounded-md border px-2 py-1 text-xs font-bold",
        chip.added
          ? "border-success/25 bg-success/10 text-success"
          : "border-destructive/25 bg-destructive/10 text-destructive",
      )}
    >
      {chip.added ? "+" : "−"}
      {chip.text}
    </span>
  {:else}
    <span class="text-xs text-muted-foreground">Belum ada perubahan</span>
  {/each}
</div>
{#if automatic.length > 0}
  <p class="text-xs text-muted-foreground">
    Ditambahkan otomatis: {automatic.map((key) => permissionText(key).name).join(", ")}
  </p>
{/if}
<div class="flex flex-wrap items-end gap-2">
  <Field label="Alasan" required {errors} class="min-w-48 flex-1">
    {#snippet children(control)}
      <Input {...control} name="reason" maxlength={500} autocomplete="off" bind:value={reason} />
    {/snippet}
  </Field>
  <Button variant="outline" onclick={onCancel}>Batal</Button>
  <SubmitButton variant="success" {submitting} disabled={blocked}>Simpan hak akses</SubmitButton>
</div>
