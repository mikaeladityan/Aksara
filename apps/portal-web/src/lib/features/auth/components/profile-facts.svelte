<script lang="ts">
  type Props = { name: string; email: string; googleLinked: boolean };
  let { name, email, googleLinked }: Props = $props();

  const facts = $derived([
    ["Nama", name],
    ["Email", email],
    ["Google", googleLinked ? "Terhubung" : "Belum terhubung"],
  ]);
</script>

<dl class="grid gap-3 rounded-md border border-border bg-card p-4 sm:grid-cols-2 lg:grid-cols-3">
  {#each facts as [term, value] (term)}
    <div class="min-w-0">
      <dt class="text-[10px] font-extrabold text-muted-foreground uppercase">{term}</dt>
      <dd class="text-sm font-medium wrap-anywhere">{value}</dd>
    </div>
  {/each}
</dl>
