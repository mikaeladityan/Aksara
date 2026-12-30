<script lang="ts">
  import { fromAction } from "svelte/attachments";
  import { enhance } from "$app/forms";
  import { resolve } from "$app/paths";
  import { signOutSubmit } from "./sign-out.ts";

  /** `id` lets a button outside the form submit it. */
  type Props = { id?: string; onSignedOut: () => void };
  let { id, onSignedOut }: Props = $props();
  let form = $state<HTMLFormElement | null>(null);

  export const submit = () => form?.requestSubmit();
</script>

<form
  {id}
  method="POST"
  action={resolve("/logout")}
  bind:this={form}
  {@attach fromAction(enhance, () => signOutSubmit(() => onSignedOut()))}
></form>
