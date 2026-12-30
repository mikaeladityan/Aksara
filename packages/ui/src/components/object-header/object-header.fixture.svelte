<script lang="ts">
  import ObjectHeader from "./object-header.svelte";
</script>

{#snippet badge()}<span>Aktif</span>{/snippet}
{#snippet actions()}<a href="#x">Nonaktifkan</a>{/snippet}

<ObjectHeader
  backHref="/organization"
  backLabel="Organisasi"
  title="Staf Dukungan"
  subtitle="Divisi Operasional"
  {badge}
  {actions}
/>
