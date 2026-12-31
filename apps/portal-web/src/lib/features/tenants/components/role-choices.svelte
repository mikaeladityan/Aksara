<script lang="ts">
  // The roles that a person may give, as checkboxes (DS-O02). A choice that they may not give does not show (DS-O03).
  import { Checkbox } from "@aksara/ui/ui/checkbox";
  import { Label } from "@aksara/ui/ui/label";
  import { ROLE_LABELS, type PortalRole } from "#lib/features/tenants/labels.ts";
  import { assignableRoles } from "#lib/features/tenants/member-rules.ts";

  type Props = { value: PortalRole[]; canHigh: boolean; errors?: string[] };
  let { value = $bindable(), canHigh, errors }: Props = $props();
  const id = $props.id();

  const toggle = (role: PortalRole, on: boolean) =>
    (value = on ? [...value, role] : value.filter((held) => held !== role));
</script>

<fieldset class="flex flex-col gap-2" aria-describedby={errors ? `${id}-error` : undefined}>
  <legend class="mb-1.5 text-[10px] font-extrabold text-muted-foreground uppercase">
    <span>Peran<span aria-hidden="true">*</span></span>
  </legend>
  {#each assignableRoles(canHigh) as role (role)}
    <div class="flex items-center gap-2">
      <Checkbox
        id="{id}-{role}"
        aria-invalid={errors ? "true" : undefined}
        bind:checked={() => value.includes(role), (on) => toggle(role, on)}
      />
      <Label for="{id}-{role}" class="text-sm font-normal">{ROLE_LABELS[role]}</Label>
    </div>
  {/each}
  {#if errors}<p id="{id}-error" class="text-xs text-destructive">{errors[0]}</p>{/if}
</fieldset>
