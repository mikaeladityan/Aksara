<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";

  type Props = {
    /** Address of the start action, with the return page. */
    action: string;
  };
  let { action }: Props = $props();
</script>

<!-- A native post: the answer is a redirect to another site, which a fetch cannot follow. -->
<form method="POST" {action} class="flex flex-col">
  <Button type="submit" variant="outline" class="w-full">
    <!-- One color: a component holds no color literal (DS-C02). -->
    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path
        d="M12.48 10.92v3.28h7.84c-.24 1.84-.853 3.187-1.787 4.133-1.147 1.147-2.933 2.4-6.053 2.4-4.827 0-8.6-3.893-8.6-8.72s3.773-8.72 8.6-8.72c2.6 0 4.507 1.027 5.907 2.347l2.307-2.307C18.747 1.44 16.133 0 12.48 0 5.867 0 .307 5.387.307 12s5.56 12 12.173 12c3.573 0 6.267-1.173 8.373-3.36 2.16-2.16 2.84-5.213 2.84-7.667 0-.76-.053-1.467-.173-2.053z"
      />
    </svg>
    Lanjutkan dengan Google
  </Button>
</form>
<div class="flex items-center gap-3 text-sm text-muted-foreground">
  <span class="h-px flex-1 bg-border"></span>
  atau
  <span class="h-px flex-1 bg-border"></span>
</div>
