<script lang="ts">
  // The module menu and the module panels: the only part of the dialog that scrolls.
  import PermissionMenu from "#lib/features/organization/components/permission-menu.svelte";
  import PermissionPanel from "#lib/features/organization/components/permission-panel.svelte";
  import { searchModules, type Level } from "#lib/features/organization/permission-draft.ts";

  type Group = { module: string; keys: readonly string[] };
  type Props = {
    groups: Group[];
    search: string;
    draft: readonly string[];
    stored: readonly string[];
    actor: { permissions: readonly string[] };
    refused: readonly string[];
    refusal?: string;
    onToggle: (key: string) => void;
    onLevel: (group: Group, level: Level) => void;
  };
  let { groups, search, draft, stored, actor, refused, refusal, onToggle, onLevel }: Props =
    $props();

  let chosen = $state<string>();
  const found = $derived(
    searchModules(groups, search).filter((group) => !chosen || group.module === chosen),
  );
  const full = (module: string) => groups.find((group) => group.module === module)!;
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3 p-4 md:flex-row md:px-5">
  <div class="flex md:min-h-0 md:w-56 md:shrink-0 md:flex-col">
    <PermissionMenu {groups} {draft} {chosen} onChoose={(module) => (chosen = module)} />
  </div>
  <section aria-label="Daftar izin" class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">
    {#each found as group (group.module)}
      <PermissionPanel
        group={full(group.module)}
        shown={group.keys}
        {draft}
        {stored}
        {actor}
        {refused}
        {refusal}
        {onToggle}
        onLevel={(next) => onLevel(full(group.module), next)}
      />
    {:else}
      <div class="py-8 text-center">
        <p class="text-sm font-bold">Tidak ada izin yang cocok</p>
        <p class="text-sm text-muted-foreground">Ubah pencarian atau pilih Semua modul.</p>
      </div>
    {/each}
  </section>
</div>
