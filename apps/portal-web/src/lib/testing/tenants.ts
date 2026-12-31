// Fixtures of the Lembaga, for server and browser tests.
import type { components } from "@aksara/api-client";

export const TENANT_A = "0197b1c2-0000-7000-8000-00000000000a";
export const TENANT_B = "0197b1c2-0000-7000-8000-00000000000b";

type Tenant = components["schemas"]["MyTenantDto"];
type Active = components["schemas"]["ActiveTenantDto"];
type TenantList = components["schemas"]["MyTenantList"];

export const tenantItem = (id: string, name: string, more: Partial<Tenant> = {}): Tenant => ({
  id,
  name,
  kind: "course",
  city: "Kota Surabaya",
  city_code: "35.78",
  roles: ["owner"],
  status: "open",
  delete_after: null,
  ...more,
});

export const activeTenant = (id: string, permissions: Active["permissions"] = []): Active => ({
  id,
  roles: ["owner"],
  permissions,
});

export const tenantList = (active: Active | null = activeTenant(TENANT_A)): TenantList => ({
  active,
  items: [tenantItem(TENANT_A, "Bimbel Cerdas"), tenantItem(TENANT_B, "SMAN 5 Surabaya")],
});

export const profileBody: components["schemas"]["TenantDto"] = {
  id: TENANT_A,
  name: "Bimbel Cerdas",
  kind: "course",
  city: "Kota Surabaya",
  city_code: "35.78",
  roles: ["owner"],
  status: "open",
  created_at: "2026-12-31T00:00:00Z",
  version: 1,
};
