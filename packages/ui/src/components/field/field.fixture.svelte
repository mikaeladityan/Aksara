<script lang="ts">
  import { Input } from "#ui/components/ui/input/index.ts";
  import Field from "./field.svelte";

  type Props = { required?: boolean; hint?: string; errors?: string[]; requiredMark?: boolean };
  let { required, hint, errors, requiredMark }: Props = $props();
</script>

<Field label="Email" {required} {requiredMark} {hint} {errors}>
  {#snippet children(control)}
    <Input {...control} />
  {/snippet}
</Field>
