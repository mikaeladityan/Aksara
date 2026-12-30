<script lang="ts" module>
  export type FieldControl = {
    id: string;
    "aria-invalid": "true" | undefined;
    "aria-describedby": string | undefined;
    "aria-required": boolean | undefined;
  };
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { Label } from "#ui/components/ui/label/index.ts";
  import { cn } from "#ui/utils.ts";

  type Props = {
    label: string;
    children: Snippet<[FieldControl]>;
    required?: boolean;
    /** False on a short form where every field is required: the mark would say nothing. */
    requiredMark?: boolean;
    hint?: string;
    errors?: string[];
    class?: string;
  };
  let {
    label,
    children,
    required,
    requiredMark = true,
    hint,
    errors,
    class: className,
  }: Props = $props();
  const id = $props.id();

  const error = $derived(errors?.[0]);
  const describedBy = $derived(
    [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(" ") || undefined,
  );
</script>

<div class={cn("flex flex-col gap-1.5", className)}>
  <Label for={id} class="text-[10px] font-extrabold text-muted-foreground uppercase">
    <!-- One span: the gap of the label would push the mark away from the text. -->
    <span>
      {label}{#if required && requiredMark}<span aria-hidden="true">*</span>{/if}
    </span>
  </Label>
  <!-- `required` stays off the control: the form validates on save with our own text (DS-O04). -->
  {@render children({
    id,
    "aria-invalid": error ? "true" : undefined,
    "aria-describedby": describedBy,
    "aria-required": required || undefined,
  })}
  {#if hint}<p id="{id}-hint" class="text-xs text-muted-foreground">{hint}</p>{/if}
  {#if error}<p id="{id}-error" class="text-xs text-destructive">{error}</p>{/if}
</div>
