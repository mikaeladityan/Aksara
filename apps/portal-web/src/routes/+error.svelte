<script lang="ts">
  import { page } from "$app/state";
  import ErrorView from "#lib/components/error-view.svelte";
</script>

<ErrorView status={page.status} message={page.error?.message} requestId={page.error?.requestId} />
