<script lang="ts">
  import { fromAction } from "svelte/attachments";
  import { enhance } from "$app/forms";
  import { resolve } from "$app/paths";

  import { signOutSubmit } from "./sign-out.ts";

  let { onSignedOut }: { onSignedOut: () => void } = $props();
  let form = $state<HTMLFormElement | null>(null);

  export const submit = () => form?.requestSubmit();
</script>

<!-- A POST, never a link: a GET must not change anything (FF08). -->
<form
  method="POST"
  action={resolve("/logout")}
  bind:this={form}
  {@attach fromAction(enhance, () => signOutSubmit(onSignedOut))}
></form>
