<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import * as DropdownMenu from "@aksara/ui/ui/dropdown-menu";
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import PencilIcon from "@lucide/svelte/icons/pencil";
  import { ACTIONS, type ActionName } from "#lib/features/accounts/actions.ts";

  type Props = {
    offered: ActionName[];
    onEdit: () => void;
    onAction: (name: ActionName) => void;
  };
  let { offered, onEdit, onAction }: Props = $props();

  let more = $state<HTMLElement | null>(null);
  /** A dialog that closes gives the focus back here: its menu item is gone. */
  export const focusMore = () => more?.focus();

  const isStatus = (name: ActionName) => name === "suspend" || name === "reactivate";
</script>

<Button variant="outline" onclick={onEdit}>
  <PencilIcon aria-hidden="true" />
  Ubah
</Button>
<DropdownMenu.Root>
  <DropdownMenu.Trigger>
    {#snippet child({ props })}
      <Button {...props} bind:ref={more} variant="outline">
        Lainnya
        <ChevronDownIcon aria-hidden="true" />
      </Button>
    {/snippet}
  </DropdownMenu.Trigger>
  <DropdownMenu.Content align="end" class="min-w-52">
    {#each offered as name (name)}
      {#if isStatus(name)}<DropdownMenu.Separator />{/if}
      <DropdownMenu.Item
        variant={name === "suspend" ? "destructive" : "default"}
        onSelect={() => onAction(name)}
      >
        {ACTIONS[name].label}
      </DropdownMenu.Item>
    {/each}
  </DropdownMenu.Content>
</DropdownMenu.Root>
