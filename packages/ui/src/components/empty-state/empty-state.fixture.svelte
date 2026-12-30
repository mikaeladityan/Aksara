<script lang="ts">
  import EmptyState from "./empty-state.svelte";

  let { withAction = false }: { withAction?: boolean } = $props();
</script>

{#snippet action()}<a href="#new">Akun baru</a>{/snippet}

<EmptyState
  title="Belum ada akun"
  description="Buat akun pertama untuk tim Anda."
  action={withAction ? action : undefined}
/>
