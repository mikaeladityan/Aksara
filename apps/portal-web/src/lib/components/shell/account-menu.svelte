<script lang="ts">
  import LogOutIcon from "@lucide/svelte/icons/log-out";
  import UserIcon from "@lucide/svelte/icons/user";
  import { Button } from "@aksara/ui/ui/button";
  import * as DropdownMenu from "@aksara/ui/ui/dropdown-menu";
  import { onMount } from "svelte";
  import { resolve } from "$app/paths";
  import { chooseTheme, currentTheme, type ThemeChoice } from "./preferences.ts";
  import SignOutForm from "./sign-out-form.svelte";

  type Props = { name: string; email: string; onSignedOut: () => void };
  let { name, email, onSignedOut }: Props = $props();

  const THEMES: { value: ThemeChoice; label: string }[] = [
    { value: "light", label: "Terang" },
    { value: "dark", label: "Gelap" },
    { value: "system", label: "Ikuti sistem" },
  ];

  let theme = $state<ThemeChoice>("system");
  // The server set the class of <html>; the menu reads it once.
  onMount(() => {
    theme = currentTheme();
  });
  let signOutForm = $state<ReturnType<typeof SignOutForm>>();

  async function pick(value: string) {
    const choice = THEMES.find((item) => item.value === value)?.value;
    if (!choice) return;
    theme = choice;
    theme = await chooseTheme(choice);
  }
</script>

<!-- Outside the menu: the menu unmounts its content when an item is chosen. -->
<SignOutForm bind:this={signOutForm} {onSignedOut} />

<DropdownMenu.Root>
  <DropdownMenu.Trigger>
    {#snippet child({ props })}
      <Button {...props} variant="ghost" aria-label="Menu akun {name}">
        <UserIcon aria-hidden="true" />
        <span class="hidden max-w-48 truncate sm:inline-block">{name}</span>
      </Button>
    {/snippet}
  </DropdownMenu.Trigger>
  <DropdownMenu.Content align="end" class="w-64">
    <div class="px-1.5 py-1 text-sm">
      <p class="font-bold wrap-anywhere">{name}</p>
      <p class="break-all text-muted-foreground">{email}</p>
    </div>
    <DropdownMenu.Separator />
    <DropdownMenu.Item>
      {#snippet child({ props })}
        <a {...props} href={resolve("account")}>Akun saya</a>
      {/snippet}
    </DropdownMenu.Item>
    <DropdownMenu.Separator />
    <DropdownMenu.RadioGroup value={theme} onValueChange={pick}>
      <DropdownMenu.GroupHeading
        class="text-[10px] font-black tracking-widest text-muted-foreground uppercase"
      >
        Tema
      </DropdownMenu.GroupHeading>
      {#each THEMES as item (item.value)}
        <DropdownMenu.RadioItem value={item.value}>{item.label}</DropdownMenu.RadioItem>
      {/each}
    </DropdownMenu.RadioGroup>
    <DropdownMenu.Separator />
    <DropdownMenu.Item onSelect={() => signOutForm?.submit()}>
      <LogOutIcon aria-hidden="true" />Keluar
    </DropdownMenu.Item>
  </DropdownMenu.Content>
</DropdownMenu.Root>
