<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    tone: "info" | "error";
    role: "status" | "alert";
    children: Snippet;
    action?: Snippet;
  };
  let { tone, role, children, action }: Props = $props();
</script>

<div
  {role}
  class={[
    "flex items-center justify-between gap-3 rounded-md border p-3 text-sm",
    tone === "info" ? "border-info/40 bg-info/10" : "border-destructive/40 bg-destructive/10",
  ]}
>
  <p>{@render children()}</p>
  {@render action?.()}
</div>
