<script lang="ts">
  import SubmitButton from "./submit-button.svelte";

  type Props = { onSubmitted: () => void };
  let { onSubmitted }: Props = $props();
  let submitting = $state(false);
</script>

<form
  onsubmit={(event) => {
    event.preventDefault();
    submitting = true;
    onSubmitted();
  }}
>
  <SubmitButton {submitting}>Masuk</SubmitButton>
</form>
