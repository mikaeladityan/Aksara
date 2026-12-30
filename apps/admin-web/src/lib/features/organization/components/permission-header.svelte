<script lang="ts">
  import * as Dialog from "@aksara/ui/ui/dialog";
  import ShieldCheckIcon from "@lucide/svelte/icons/shield-check";

  type Props = { title: string; line?: string };
  let { title, line }: Props = $props();
</script>

<div class="flex shrink-0 items-start gap-3 border-b border-border p-4 pr-14 md:p-5 md:pr-14">
  <span class="rounded-md bg-primary/10 p-2.5 text-primary">
    <ShieldCheckIcon class="size-5" aria-hidden="true" />
  </span>
  <div class="flex min-w-0 flex-col gap-0.5">
    <Dialog.Title class="text-base font-bold text-foreground">{title}</Dialog.Title>
    {#if line}<Dialog.Description>{line}</Dialog.Description>{/if}
  </div>
</div>
