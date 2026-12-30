<script lang="ts">
  import CopyIcon from "@lucide/svelte/icons/copy";
  import DownloadIcon from "@lucide/svelte/icons/download";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Checkbox } from "@aksara/ui/ui/checkbox";
  import { Label } from "@aksara/ui/ui/label";
  import { toast } from "svelte-sonner";
  import { beforeNavigate } from "$app/navigation";

  type Props = { codes: string[]; continueLabel: string; onContinue: () => void };
  let { codes, continueLabel, onContinue }: Props = $props();
  const id = $props.id();

  let saved = $state(false);
  let asked = $state(false);
  let copyError = $state<string>();
  let checkbox = $state<HTMLButtonElement | null>(null);
  const text = $derived(`${codes.join("\n")}\n`);

  async function copy() {
    copyError = undefined;
    try {
      await navigator.clipboard.writeText(text);
      toast.success("Kode disalin.");
    } catch {
      copyError = "Browser menolak menyalin. Unduh atau catat kodenya.";
    }
  }

  function download() {
    const url = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
    const link = document.createElement("a");
    link.href = url;
    link.download = "aksara-kode-pemulihan.txt";
    link.click();
    URL.revokeObjectURL(url);
  }

  /** The button, and a sheet that was asked to close. */
  export function proceed() {
    if (saved) return onContinue();
    asked = true;
    checkbox?.focus();
  }

  // Back and a link stay inside the app, so `beforeunload` does not run. A full unload is its case.
  beforeNavigate(({ type, cancel }) => {
    if (saved || type === "leave") return;
    cancel();
    proceed();
  });

  // The codes are gone after a reload: the browser asks first.
  function warn(event: BeforeUnloadEvent) {
    if (!saved) event.preventDefault();
  }
</script>

<svelte:window onbeforeunload={warn} />

<div class="flex flex-col gap-4">
  <p class="text-sm">
    Kode hanya tampil sekali. Pakai satu kode kalau HP Anda hilang. Setiap kode berlaku satu kali.
  </p>
  <ul
    class="grid grid-cols-1 gap-2 sm:grid-cols-2 rounded-md border border-border bg-muted p-4 text-sm"
  >
    {#each codes as code (code)}
      <li class="font-mono whitespace-nowrap tabular-nums">{code}</li>
    {/each}
  </ul>
  <div class="flex gap-2">
    <Button variant="outline" size="sm" onclick={copy}>
      <CopyIcon aria-hidden="true" />Salin
    </Button>
    <Button variant="outline" size="sm" onclick={download}>
      <DownloadIcon aria-hidden="true" />Unduh
    </Button>
  </div>
  <FormAlert message={copyError} />
  <div class="flex flex-col gap-1.5">
    <div class="flex items-center gap-2">
      <Checkbox
        {id}
        bind:ref={checkbox}
        bind:checked={saved}
        aria-invalid={asked && !saved ? "true" : undefined}
        aria-describedby={asked && !saved ? `${id}-error` : undefined}
      />
      <Label for={id}>Saya sudah menyimpan kode ini</Label>
    </div>
    {#if asked && !saved}
      <p id="{id}-error" class="text-xs text-destructive">Centang dulu setelah kode tersimpan.</p>
    {/if}
  </div>
  <Button onclick={proceed}>{continueLabel}</Button>
</div>
