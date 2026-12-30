<script lang="ts">
  import { can, type Grants } from "@aksara/api-client";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { Button } from "@aksara/ui/ui/button";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import { useQueryClient } from "@tanstack/svelte-query";
  import { fromAction } from "svelte/attachments";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { actionForm } from "#lib/features/organization/action-form.ts";
  import { positionChoices } from "#lib/features/organization/chart.ts";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import { positionListOptions } from "#lib/features/organization/queries.ts";
  import { newPositionRoleForm, roleForm } from "#lib/features/organization/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    division: ChartDivision;
    actor: Grants;
    roleData: SuperValidated<z.infer<typeof roleForm>, FormMessage>;
    positionRoleData: SuperValidated<z.infer<typeof newPositionRoleForm>, FormMessage>;
    onRole: (id: string) => void;
  };
  let { division, actor, roleData, positionRoleData, onRole }: Props = $props();
  const client = useQueryClient();

  const canAdd = $derived(
    can(actor, "POST /admin/roles") && division.status === "active" && !division.is_system,
  );
  const canCreatePosition = $derived(can(actor, "POST /admin/positions"));
  const roles = $derived(
    division.roles.toSorted((a, b) => (a.position.rank ?? 0) - (b.position.rank ?? 0)),
  );

  // svelte-ignore state_referenced_locally
  const existing = actionForm(roleData, { id: "add-role", schema: roleForm });
  // svelte-ignore state_referenced_locally
  const fresh = actionForm(positionRoleData, {
    id: "add-position-role",
    schema: newPositionRoleForm,
  });
  const { form: existingValues, message: existingMessage, submitting: adding } = existing;
  const { form: freshValues, errors: freshErrors, message: freshMessage } = fresh;

  // State: the create row decides again when the list arrives after the typed text.
  let names = $state.raw<string[]>([]);
  async function positions(text?: string) {
    const { items } = await client.query(positionListOptions());
    names = items.map((item) => item.name.toLocaleLowerCase("id"));
    return positionChoices(items, division, text ?? "");
  }

  function add(positionId: string | undefined) {
    if (!positionId) return;
    $existingValues = { division_id: division.id, position_id: positionId };
    existing.submit();
  }
  function createAndAdd(name: string) {
    $freshValues = { division_id: division.id, name };
    fresh.submit();
  }

  const failure = $derived(
    $existingMessage?.type === "error"
      ? $existingMessage.text
      : $freshMessage?.type === "error"
        ? $freshMessage.text
        : $freshErrors.name?.[0],
  );
</script>

{#if roles.length}
  <ul class="flex flex-col gap-1">
    {#each roles as role (role.id)}
      <li>
        <Button
          variant="outline"
          class="h-auto w-full justify-between py-2 whitespace-normal"
          onclick={() => onRole(role.id)}
        >
          <span class="text-left [overflow-wrap:anywhere]">{role.position.name}</span>
          <span class="flex items-center gap-1 text-xs text-muted-foreground">
            {role.account_count} akun
            <ChevronRightIcon aria-hidden="true" />
          </span>
        </Button>
      </li>
    {/each}
  </ul>
{:else}
  <p class="text-sm text-muted-foreground">Belum ada jabatan di divisi ini.</p>
{/if}

{#if canAdd}
  <form method="POST" action="?/createRole" {@attach fromAction(existing.enhance)}>
    <Field label="Tambah jabatan">
      {#snippet children(control)}
        <ReferenceCombobox
          {...control}
          local
          disabled={$adding}
          placeholder="Pilih posisi"
          search={positions}
          create={canCreatePosition
            ? {
                label: (text) =>
                  names.includes(text.toLocaleLowerCase("id"))
                    ? undefined
                    : `Buat posisi “${text}”`,
                run: createAndAdd,
              }
            : undefined}
          bind:value={() => undefined, add}
        />
      {/snippet}
    </Field>
  </form>
  <!-- The second form has no field of its own: the combobox fills and sends it. -->
  <form method="POST" action="?/createPositionRole" {@attach fromAction(fresh.enhance)}></form>
  <FormAlert message={failure} />
{/if}
