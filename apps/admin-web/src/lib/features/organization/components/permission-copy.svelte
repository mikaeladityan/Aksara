<script lang="ts">
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { useQueryClient } from "@tanstack/svelte-query";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import { copyFrom } from "#lib/features/organization/permission-draft.ts";
  import { choices, roleOptions } from "#lib/features/organization/queries.ts";

  type Props = {
    roleId: string;
    autoOpen: boolean;
    stored: readonly string[];
    actor: { permissions: readonly string[] };
    /** The draft of the source, and the line that says what happened. */
    onCopy: (draft: string[] | undefined, notice: string) => void;
  };
  let { roleId, autoOpen, stored, actor, onCopy }: Props = $props();
  const client = useQueryClient();

  // A Jabatan is not a source for itself.
  const search = async (q?: string) =>
    (await choices("role")(q)).filter((option) => option.id !== roleId);

  async function pick(sourceId: string) {
    try {
      const source = await client.query(roleOptions(sourceId));
      const { draft, kept } = copyFrom(source.permissions, stored, actor);
      const name = jabatanName(source.division.name, source.position.name);
      const rest = kept.length > 0 ? " Izin yang tidak Anda pegang tetap seperti semula." : "";
      onCopy(
        draft,
        `Pilihan diganti dengan hak akses ${name}. Periksa ringkasannya, lalu simpan.${rest}`,
      );
    } catch {
      onCopy(undefined, "Data belum bisa dimuat.");
    }
  }
</script>

<ReferenceCombobox
  aria-label="Salin dari Jabatan"
  class="w-auto"
  placeholder="Salin dari Jabatan…"
  {search}
  {autoOpen}
  bind:value={() => undefined, (id) => id && pick(id)}
/>
