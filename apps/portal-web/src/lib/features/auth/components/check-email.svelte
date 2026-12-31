<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { Button } from "@aksara/ui/ui/button";

  /** The same card for every email: it says nothing about an account (BR5, BR11). */
  type Props = { email: string; text: string; onResend: () => void };
  let { email, text, onResend }: Props = $props();
</script>

<p class="text-center text-sm font-bold break-all">{email}</p>
<FormAlert tone="success" message={text} />
<Button variant="outline" onclick={onResend}>Kirim ulang</Button>
