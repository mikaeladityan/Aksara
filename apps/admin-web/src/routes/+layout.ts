import { getQueryClient } from "#lib/query/client.ts";

export const load = () => ({ queryClient: getQueryClient() });
