<script lang="ts">
  import { Toaster, type ToasterProps } from "svelte-sonner";
  import { type Theme, themeOfClass } from "./theme.ts";

  let { ...restProps }: ToasterProps = $props();
  let theme = $state<Theme>("system");

  // The class of <html> is outside Svelte: the account menu changes it.
  $effect(() => {
    const root = document.documentElement;
    const read = () => (theme = themeOfClass(root.className));
    read();
    const observer = new MutationObserver(read);
    observer.observe(root, { attributes: true, attributeFilter: ["class"] });
    return () => observer.disconnect();
  });
</script>

<Toaster
  {theme}
  style="--normal-bg: var(--popover); --normal-text: var(--popover-foreground); --normal-border: var(--border); font-family: var(--font-sans)"
  {...restProps}
/>
