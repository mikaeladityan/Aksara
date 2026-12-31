<!-- The home page with what the signed-in layout gives it: a query cache and the two contexts. -->
<script lang="ts">
  import { QueryClient, QueryClientProvider } from "@tanstack/svelte-query";
  import { tenantKeys } from "#lib/features/tenants/queries.ts";
  import { setRefresh, setTenantChange } from "#lib/query/tabs.ts";
  import Home from "./routes/(app)/+page.svelte";

  type Props = { name: string; tenantName: string };
  let { name, tenantName }: Props = $props();

  const client = new QueryClient({ defaultOptions: { queries: { staleTime: Infinity } } });
  // The fixture reads the names once: a test renders it anew.
  // svelte-ignore state_referenced_locally
  client.setQueryData(tenantKeys.mine(), {
    items: [
      {
        id: "0197b1c2-0000-7000-8000-00000000000a",
        name: tenantName,
        kind: "course",
        city: "Kota Surabaya",
        roles: ["owner"],
        status: "open",
        delete_after: null,
      },
    ],
  });
  // svelte-ignore state_referenced_locally
  client.setQueryData(tenantKeys.invitations(), {
    items: [
      {
        id: "0197b1c2-0000-7000-8000-0000000000dd",
        tenant_name: tenantName,
        roles: ["teacher"],
        days_left: 5,
      },
    ],
  });
  setRefresh(() => {});
  setTenantChange(async () => {});
</script>

<QueryClientProvider {client}>
  <!-- reason of the cast: the page reads only the actor until its sheet opens -->
  <Home data={{ actor: { name } } as never} params={{}} form={null} />
</QueryClientProvider>
