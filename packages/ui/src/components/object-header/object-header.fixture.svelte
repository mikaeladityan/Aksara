<script lang="ts">
  import ObjectHeader from "./object-header.svelte";

  let { title = "Staf Dukungan" }: { title?: string } = $props();
</script>

{#snippet badge()}<span>Aktif</span>{/snippet}
{#snippet actions()}<a href="#x">Nonaktifkan</a>{/snippet}

<ObjectHeader
  backHref="/organization"
  backLabel="Organisasi"
  {title}
  subtitle="Divisi Operasional"
  {badge}
  {actions}
/>
