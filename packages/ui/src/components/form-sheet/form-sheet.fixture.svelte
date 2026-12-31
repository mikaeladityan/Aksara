<script lang="ts">
  import UserIcon from "@lucide/svelte/icons/user";
  import { Button } from "#ui/components/ui/button/index.ts";
  import { Input } from "#ui/components/ui/input/index.ts";
  import FormSheet from "./form-sheet.svelte";

  type Props = {
    onClose?: () => void;
    withNotice?: boolean;
    intercept?: () => boolean;
    title?: string;
    help?: string;
  };
  let {
    onClose,
    withNotice = false,
    intercept,
    title = "Akun baru",
    help = "Akun wajib ganti password.",
  }: Props = $props();

  let open = $state(false);
  let name = $state("");
</script>

{#snippet banner()}<p>Data ini sudah berubah.</p>{/snippet}

<Button onclick={() => (open = true)}>Akun baru</Button>

<FormSheet
  {open}
  {title}
  {help}
  icon={UserIcon}
  notice={withNotice ? banner : undefined}
  {intercept}
  isDirty={() => name !== ""}
  onClose={() => {
    open = false;
    name = "";
    onClose?.();
  }}
>
  {#snippet children(close)}
    <Input aria-label="Nama" bind:value={name} />
    <Button variant="outline" onclick={close}>Batal</Button>
  {/snippet}
</FormSheet>
