<script lang="ts" module>
  export type StatusTone = "neutral" | "success" | "warning" | "info" | "destructive";
</script>

<script lang="ts">
  import { Badge } from "#ui/components/ui/badge/index.ts";
  import { cn } from "#ui/utils.ts";

  type Props = { label: string; tone?: StatusTone; class?: string };
  let { label, tone = "neutral", class: className }: Props = $props();

  // DS-C08: one color, one meaning.
  const TONES: Record<StatusTone, string> = {
    neutral: "border-border bg-muted text-muted-foreground",
    success: "border-success/25 bg-success/10 text-success",
    warning: "border-warning/25 bg-warning/10 text-warning",
    info: "border-info/25 bg-info/10 text-info",
    destructive: "border-destructive/25 bg-destructive/10 text-destructive",
  };
</script>

<Badge variant="outline" class={cn(TONES[tone], className)}>{label}</Badge>
