<script lang="ts">
  import LogOutIcon from "@lucide/svelte/icons/log-out";
  import UserIcon from "@lucide/svelte/icons/user";
  import { Button } from "@aksara/ui/ui/button";
  import * as DropdownMenu from "@aksara/ui/ui/dropdown-menu";
  import SignOutForm from "./sign-out-form.svelte";

  type Props = { name: string; email: string };
  let { name, email }: Props = $props();

  let signOutForm = $state<ReturnType<typeof SignOutForm>>();
</script>

<!-- Outside the menu: the menu unmounts its content when an item is chosen. -->
<SignOutForm bind:this={signOutForm} />

<DropdownMenu.Root>
  <DropdownMenu.Trigger>
    {#snippet child({ props })}
      <Button {...props} variant="ghost" aria-label="Menu akun {name}">
        <UserIcon aria-hidden="true" />
        <span class="hidden sm:inline">{name}</span>
      </Button>
    {/snippet}
  </DropdownMenu.Trigger>
  <DropdownMenu.Content align="end" class="w-64">
    <div class="px-1.5 py-1 text-sm">
      <p class="font-bold">{name}</p>
      <p class="break-all text-muted-foreground">{email}</p>
    </div>
    <DropdownMenu.Separator />
    <DropdownMenu.Item onSelect={() => signOutForm?.submit()}>
      <LogOutIcon aria-hidden="true" />Keluar
    </DropdownMenu.Item>
  </DropdownMenu.Content>
</DropdownMenu.Root>
