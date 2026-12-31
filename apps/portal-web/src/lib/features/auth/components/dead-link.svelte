<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { Button } from "@aksara/ui/ui/button";

  type Props = { href: string; action: string };
  let { href, action }: Props = $props();
</script>

<FormAlert tone="info" message="Tautan ini sudah tidak berlaku." />
<Button {href}>{action}</Button>
