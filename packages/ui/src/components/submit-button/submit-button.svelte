<script lang="ts">
  import LoaderCircleIcon from "@lucide/svelte/icons/loader-circle";
  import { Button, type ButtonProps } from "#ui/components/ui/button/index.ts";

  type Props = Omit<ButtonProps, "type" | "href"> & { submitting?: boolean };
  let { submitting = false, disabled, children, ...restProps }: Props = $props();
</script>

<Button
  {...restProps}
  type="submit"
  disabled={submitting || disabled}
  aria-busy={submitting || undefined}
>
  {#if submitting}<LoaderCircleIcon class="animate-spin" aria-hidden="true" />{/if}
  {@render children?.()}
</Button>
