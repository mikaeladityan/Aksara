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
    <!-- The mark keeps its four brand colors on every theme. -->
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path
        class="fill-google-blue"
        d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"
      />
      <path
        class="fill-google-green"
        d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"
      />
      <path
        class="fill-google-yellow"
        d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l3.66-2.84z"
      />
      <path
        class="fill-google-red"
        d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"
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
