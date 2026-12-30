<script lang="ts">
  import PasswordInput from "./password-input.svelte";

  type Props = { onSubmitted: () => void };
  let { onSubmitted }: Props = $props();
</script>

<form
  onsubmit={(event) => {
    event.preventDefault();
    onSubmitted();
  }}
>
  <PasswordInput aria-label="Password" name="password" />
</form>
