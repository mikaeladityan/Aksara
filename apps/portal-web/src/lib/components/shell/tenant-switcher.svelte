<script lang="ts">
  import Building2Icon from "@lucide/svelte/icons/building-2";
  import ChevronsUpDownIcon from "@lucide/svelte/icons/chevrons-up-down";
  import { Button } from "@aksara/ui/ui/button";
  import * as DropdownMenu from "@aksara/ui/ui/dropdown-menu";

  type Props = {
    /** The own open Lembaga. */
    tenants: { id: string; name: string }[];
    activeId: string | null;
    onSwitch: (id: string) => void;
  };
  let { tenants, activeId, onSwitch }: Props = $props();
  const active = $derived(tenants.find((tenant) => tenant.id === activeId));

  function pick(id: string) {
    if (id !== activeId) onSwitch(id);
  }
</script>

{#if tenants.length > 0}
  <DropdownMenu.Root>
    <DropdownMenu.Trigger>
      {#snippet child({ props })}
        <Button
          {...props}
          variant="outline"
          class="max-w-40 min-w-0 sm:max-w-64"
          aria-label={active ? `Lembaga: ${active.name}` : "Pilih Lembaga"}
        >
          <Building2Icon aria-hidden="true" />
          <span class="truncate">{active?.name ?? "Pilih Lembaga"}</span>
          <ChevronsUpDownIcon aria-hidden="true" />
        </Button>
      {/snippet}
    </DropdownMenu.Trigger>
    <DropdownMenu.Content align="end" class="w-64">
      <DropdownMenu.RadioGroup value={activeId ?? ""} onValueChange={pick}>
        <DropdownMenu.GroupHeading
          class="text-[10px] font-black tracking-widest text-muted-foreground uppercase"
        >
          Lembaga Anda
        </DropdownMenu.GroupHeading>
        {#each tenants as tenant (tenant.id)}
          <DropdownMenu.RadioItem value={tenant.id}>
            <span class="wrap-anywhere">{tenant.name}</span>
          </DropdownMenu.RadioItem>
        {/each}
      </DropdownMenu.RadioGroup>
    </DropdownMenu.Content>
  </DropdownMenu.Root>
{/if}
