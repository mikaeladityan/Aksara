<script lang="ts">
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { Checkbox } from "@aksara/ui/ui/checkbox";
  import { Label } from "@aksara/ui/ui/label";
  import * as RadioGroup from "@aksara/ui/ui/radio-group";
  import { cn } from "@aksara/ui/utils";
  import { LEVELS } from "#lib/features/organization/permission-labels.ts";
  import {
    cardAllowed,
    levelAllowed,
    levelOf,
    moduleText,
    permissionText,
    type Level,
  } from "#lib/features/organization/permission-draft.ts";

  type Actor = { permissions: readonly string[] };
  type Group = { module: string; keys: readonly string[] };
  type Props = {
    /** The whole module: the levels and the count. */
    group: Group;
    /** The cards that show, after the search. */
    shown: readonly string[];
    draft: readonly string[];
    stored: readonly string[];
    actor: Actor;
    /** Keys that the last save refused. */
    refused: readonly string[];
    /** Why it refused them. */
    refusal?: string;
    onToggle: (key: string) => void;
    onLevel: (level: Level) => void;
  };
  let { group, shown, draft, stored, actor, refused, refusal, onToggle, onLevel }: Props = $props();
  const id = $props.id();

  const text = $derived(moduleText(group.module));
  const level = $derived(levelOf(group, draft));
  const held = $derived(group.keys.filter((key) => draft.includes(key)).length);
  const LEVEL_NAMES = ["none", "read", "full"] as const;
</script>

<section class="rounded-md border border-border" aria-labelledby="{id}-title">
  <div class="flex flex-wrap items-center gap-3 border-b border-border bg-muted/50 p-3">
    <div class="mr-auto flex flex-col gap-0.5">
      <h3 id="{id}-title" class="text-sm font-bold">{text.label}</h3>
      {#if text.line}<p class="text-xs text-muted-foreground">{text.line}</p>{/if}
    </div>
    {#if level === "custom"}<StatusBadge label={LEVELS.custom} tone="info" />{/if}
    <RadioGroup.Root
      class="gap-1 rounded-md border border-input bg-card p-0.5"
      aria-label="Level {text.label}"
      orientation="horizontal"
      bind:value={() => (level === "custom" ? "" : level), (next) => onLevel(next as Level)}
    >
      {#each LEVEL_NAMES as name (name)}
        <RadioGroup.Item value={name} disabled={!levelAllowed(actor, group, name, draft)}>
          {LEVELS[name]}
        </RadioGroup.Item>
      {/each}
    </RadioGroup.Root>
    <span class="font-mono text-xs text-muted-foreground tabular-nums">
      {held} / {group.keys.length}
    </span>
  </div>
  <div class="grid gap-2 p-3 sm:grid-cols-2">
    {#each shown as key (key)}
      {const info = $derived(permissionText(key))}
      {const checked = $derived(draft.includes(key))}
      {const off = $derived(!cardAllowed(actor, draft, key))}
      {const marked = $derived(refused.includes(key))}
      <div
        class={cn(
          "relative flex gap-3 rounded-md border border-border p-3",
          checked && "border-input bg-muted",
          marked && "border-destructive",
        )}
      >
        <div class="flex min-w-0 flex-col gap-1">
          <div class="flex flex-wrap items-center gap-2">
            <!-- The overlay makes the whole card the label; the name stays the accessible name. -->
            <Label for="{id}-{key}" class="text-sm font-bold after:absolute after:inset-0">
              {info.name}
            </Label>
            {#if checked && !stored.includes(key)}<StatusBadge
                label="Baru"
                tone="success"
                class="bg-card"
              />{/if}
          </div>
          <p id="{id}-{key}-line" class="text-xs text-muted-foreground">{info.line}</p>
          {#if off || marked}
            <p id="{id}-{key}-why" class="text-xs font-bold text-warning">
              {marked && refusal ? refusal : "Anda tidak memegang izin ini"}
            </p>
          {/if}
        </div>
        <!-- After the text in the DOM, so it stays above the overlay of the label. -->
        <Checkbox
          id="{id}-{key}"
          class="order-first mt-0.5"
          disabled={off}
          aria-describedby="{id}-{key}-line{off || marked ? ` ${id}-${key}-why` : ''}"
          bind:checked={() => checked, () => onToggle(key)}
        />
      </div>
    {/each}
  </div>
</section>
