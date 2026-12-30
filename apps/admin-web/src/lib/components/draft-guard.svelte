<script lang="ts">
  // The question before a link or Back drops the draft of a sheet (DS-O05). The sheet asks by itself
  // when its own buttons close it.
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { guardDraft } from "#lib/draft-guard.svelte.ts";

  type Props = { isDirty: () => boolean };
  let { isDirty }: Props = $props();
  const guard = guardDraft(() => isDirty());
</script>

<DiscardDialog open={guard.asking} onDiscard={guard.leave} onCancel={guard.stay} />
