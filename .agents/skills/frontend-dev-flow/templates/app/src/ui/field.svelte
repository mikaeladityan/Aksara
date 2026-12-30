<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";

  type Props = Omit<HTMLInputAttributes, "value"> & {
    label: string;
    name: string;
    value: string;
    errors?: string[];
  };
  let { label, name, value = $bindable(), errors, required, ...rest }: Props = $props();
  const id = $props.id();
</script>

<div class="flex flex-col gap-1">
  <label for={id} class="text-xs font-bold text-muted-foreground">
    {label}{#if required}<span aria-hidden="true"> *</span>{/if}
  </label>
  <!-- `required` stays off the input: the form validates on save with our own text (DS-O04). -->
  <input
    {id}
    {name}
    bind:value
    aria-required={required}
    aria-invalid={errors ? "true" : undefined}
    aria-describedby={errors ? `${id}-error` : undefined}
    class="min-h-9 rounded-md border border-input bg-card px-3 text-sm focus-visible:outline-2 focus-visible:outline-ring"
    {...rest}
  />
  {#if errors}<p id="{id}-error" class="text-xs text-destructive">{errors[0]}</p>{/if}
</div>
