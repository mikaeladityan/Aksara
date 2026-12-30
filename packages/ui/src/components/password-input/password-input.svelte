<script lang="ts">
  import EyeIcon from "@lucide/svelte/icons/eye";
  import EyeOffIcon from "@lucide/svelte/icons/eye-off";
  import type { HTMLInputAttributes } from "svelte/elements";
  import { Button } from "#ui/components/ui/button/index.ts";
  import { Input } from "#ui/components/ui/input/index.ts";
  import * as Tooltip from "#ui/components/ui/tooltip/index.ts";
  import { cn, type WithElementRef } from "#ui/utils.ts";

  type Props = WithElementRef<Omit<HTMLInputAttributes, "type" | "files">>;
  let {
    ref = $bindable(null),
    value = $bindable(),
    class: className,
    ...restProps
  }: Props = $props();

  let visible = $state(false);
  const action = $derived(visible ? "Sembunyikan password" : "Tampilkan password");
</script>

<div class="relative">
  <Input
    bind:ref
    bind:value
    type={visible ? "text" : "password"}
    class={cn("pr-11", className)}
    {...restProps}
  />
  <Tooltip.Provider>
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="icon"
            class="absolute top-0 right-0 text-muted-foreground"
            aria-label={action}
            onclick={() => (visible = !visible)}
          >
            {#if visible}<EyeOffIcon aria-hidden="true" />{:else}<EyeIcon aria-hidden="true" />{/if}
          </Button>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content>{action}</Tooltip.Content>
    </Tooltip.Root>
  </Tooltip.Provider>
</div>
