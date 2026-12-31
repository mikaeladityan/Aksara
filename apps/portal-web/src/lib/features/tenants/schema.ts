import { z } from "zod";

/**
 * Every form of a tenant page extends this. `tenant_id` is the Lembaga that the page shows, filled when the page makes
 * the form. It goes to the API as X-Expected-Tenant (AB12). A missing value ends in the text of tenant_changed.
 */
export const tenantForm = z.object({ tenant_id: z.string() });

/** The body of PUT /bff/active-tenant. */
export const switchTenant = z.object({ tenant_id: z.uuid() });
