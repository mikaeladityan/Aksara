<script lang="ts">
  // The dialog behind a button that closes it, as a page holds it.
  import PermissionDialog from "#lib/features/organization/components/permission-dialog.svelte";
  import { actor, roleId } from "#lib/testing/permissions.ts";

  let open = $state(false);
</script>

<button onclick={() => (open = true)}>Buka dialog</button>
<PermissionDialog {roleId} {actor} {open} copy={false} onClose={() => (open = false)} />
