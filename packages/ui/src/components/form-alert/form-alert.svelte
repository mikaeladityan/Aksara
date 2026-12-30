<script lang="ts">
  import type { Attachment } from "svelte/attachments";
  import { Alert, AlertDescription } from "#ui/components/ui/alert/index.ts";
  import { Button } from "#ui/components/ui/button/index.ts";

  type Tone = "error" | "info" | "success";
  type Props = { message?: string; tone?: Tone; class?: string; onReload?: () => void };
  let { message, tone = "error", class: className, onReload }: Props = $props();

  const VARIANT = { error: "destructive", info: "info", success: "success" } as const;

  /** Runs again for a new text, so a second error also takes the focus. */
  const focusOnError =
    (text: string): Attachment<HTMLElement> =>
    (node) => {
      if (tone === "error" && text) node.focus();
    };
</script>

{#if message}
  <Alert
    variant={VARIANT[tone]}
    role={tone === "error" ? "alert" : "status"}
    tabindex={-1}
    class={className}
    {@attach focusOnError(message)}
  >
    <AlertDescription>
      {message}
      {#if onReload}
        <Button variant="outline" size="sm" class="mt-2 flex text-foreground" onclick={onReload}>
          Muat ulang
        </Button>
      {/if}
    </AlertDescription>
  </Alert>
{/if}
