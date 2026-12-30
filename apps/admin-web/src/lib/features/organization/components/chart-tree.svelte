<script lang="ts">
  // One level of the chart and, inside it, the levels below. Nested lists for a screen reader; from
  // 768 px the same lists draw as boxes with lines.
  import { Button } from "@aksara/ui/ui/button";
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import LockIcon from "@lucide/svelte/icons/lock";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import { countsOf, type TreeNode } from "#lib/features/organization/tree.ts";
  import ChartTree from "./chart-tree.svelte";

  type Props = {
    nodes: TreeNode<ChartDivision>[];
    folded: ReadonlySet<string>;
    matches?: { visible: Set<string>; divisions: Set<string>; roles: Set<string> };
    openId?: string;
    label?: string;
    root?: boolean;
    onToggle: (id: string) => void;
    onDivision: (id: string) => void;
    onRole: (id: string) => void;
  };
  let {
    nodes,
    folded,
    matches,
    openId,
    label,
    root = false,
    onToggle,
    onDivision,
    onRole,
  }: Props = $props();

  const shown = $derived(
    (matches ? nodes.filter((node) => matches.visible.has(node.id)) : nodes).map((node) => ({
      node,
      counts: countsOf(node),
      // A search opens every level that it keeps.
      open: matches !== undefined || !folded.has(node.id),
      // A level without a shown Divisi is not drawn: it would leave a line into nothing.
      below: node.children.some((child) => !matches || matches.visible.has(child.id)),
    })),
  );
  const byRank = (node: ChartDivision) =>
    node.roles.toSorted(
      (a, b) => (a.position.rank ?? 0) - (b.position.rank ?? 0) || a.id.localeCompare(b.id),
    );
</script>

<ul class={["org-tree", root && "org-root"]} aria-label={label}>
  {#each shown as { node, counts, open, below } (node.id)}
    <li>
      <div
        class={[
          "org-box flex w-full flex-col rounded-md border border-border bg-card md:w-52",
          matches?.divisions.has(node.id) && "outline-2 outline-warning",
        ]}
      >
        <div class="flex items-start justify-between gap-1 border-b border-border p-2">
          <div class="min-w-0">
            <Button
              variant="ghost"
              class="h-auto min-h-6 max-w-full min-w-0 shrink justify-start px-1 py-0.5 text-left text-sm font-bold whitespace-normal"
              data-node={node.id}
              onclick={() => onDivision(node.id)}
            >
              <span class="min-w-0 [overflow-wrap:anywhere]">{node.name}</span>
            </Button>
            <p class="px-1 text-[11px] text-muted-foreground">
              {counts.roles} jabatan · {counts.accounts} akun
            </p>
          </div>
          {#if node.children.length}
            <Button
              variant="ghost"
              size="icon"
              class="size-8"
              aria-expanded={open}
              aria-label="{open ? 'Lipat' : 'Buka'} {node.name}"
              disabled={matches !== undefined}
              onclick={() => onToggle(node.id)}
            >
              {#if open}
                <ChevronDownIcon aria-hidden="true" />
              {:else}
                <ChevronRightIcon aria-hidden="true" />
              {/if}
            </Button>
          {/if}
        </div>
        {#if node.roles.length}
          <ul class="flex flex-col p-1.5" aria-label="Jabatan {node.name}">
            {#each byRank(node) as role (role.id)}
              <li class="org-role">
                <Button
                  variant="ghost"
                  class={[
                    "h-auto min-h-7 w-full justify-between gap-2 px-2 py-1 text-xs font-medium whitespace-normal",
                    openId === role.id && "bg-muted font-bold",
                    matches?.roles.has(role.id) && "outline-2 outline-warning outline-solid",
                  ]}
                  data-node={role.id}
                  onclick={() => onRole(role.id)}
                >
                  <span class="flex min-w-0 items-center gap-1 text-left">
                    <span class="[overflow-wrap:anywhere]">{role.position.name}</span>
                    {#if role.position.is_system}
                      <LockIcon class="size-3 text-muted-foreground" aria-label="Jabatan sistem" />
                    {/if}
                  </span>
                  <span class="shrink-0 text-[11px] font-normal text-muted-foreground">
                    {role.account_count} akun
                  </span>
                </Button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
      {#if below && open}
        <ChartTree
          nodes={node.children}
          {folded}
          {matches}
          {openId}
          {onToggle}
          {onDivision}
          {onRole}
        />
      {/if}
    </li>
  {/each}
</ul>

<style>
  /* Below 768 px: an indented list. */
  .org-tree {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .org-tree:not(.org-root) {
    margin-top: 0.75rem;
    padding-left: 1rem;
    border-left: 1px solid var(--input);
  }

  /* From 768 px: boxes with lines. Each item draws the half lines to its siblings. */
  @media (min-width: 768px) {
    .org-tree {
      flex-direction: row;
      justify-content: center;
      align-items: flex-start;
      gap: 0;
      position: relative;
    }
    .org-tree:not(.org-root) {
      margin-top: 0;
      padding: 20px 0 0;
      border-left: 0;
    }
    .org-tree:not(.org-root)::before {
      content: "";
      position: absolute;
      top: 0;
      left: 50%;
      height: 20px;
      border-left: 1px solid var(--input);
    }
    .org-tree > li {
      display: flex;
      flex-direction: column;
      align-items: center;
      position: relative;
      padding: 20px 10px 0;
    }
    .org-root > li {
      padding-top: 0;
    }
    .org-tree:not(.org-root) > li::before,
    .org-tree:not(.org-root) > li::after {
      content: "";
      position: absolute;
      top: 0;
      right: 50%;
      width: 50%;
      height: 20px;
      border-top: 1px solid var(--input);
    }
    .org-tree:not(.org-root) > li::after {
      right: auto;
      left: 50%;
      border-left: 1px solid var(--input);
    }
    .org-tree:not(.org-root) > li:only-child {
      padding-top: 0;
    }
    .org-tree:not(.org-root) > li:only-child::before,
    .org-tree:not(.org-root) > li:only-child::after {
      display: none;
    }
    .org-tree:not(.org-root) > li:first-child::before,
    .org-tree:not(.org-root) > li:last-child::after {
      border-top: 0;
    }
    .org-tree:not(.org-root) > li:last-child::before {
      border-right: 1px solid var(--input);
    }
  }
</style>
