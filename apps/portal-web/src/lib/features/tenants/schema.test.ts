// The inputs of a form have a maximum (FF05).
import { expect, test } from "vitest";
import { inviteMemberForm, ROLES, tenantForm } from "./schema.ts";
import { TENANT_A } from "#lib/testing/tenants.ts";

test("a Lembaga id is at most 36 characters", () => {
  expect(tenantForm.safeParse({ tenant_id: TENANT_A }).success).toBe(true);
  expect(tenantForm.safeParse({ tenant_id: `${TENANT_A}0` }).success).toBe(false);
});

test("the roles are at most the roles that exist", () => {
  const form = (roles: string[]) =>
    inviteMemberForm.safeParse({ tenant_id: TENANT_A, email: "a@b.test", key: TENANT_A, roles });
  expect(form([...ROLES]).success).toBe(true);
  expect(form([...ROLES, "teacher"]).success).toBe(false);
});
