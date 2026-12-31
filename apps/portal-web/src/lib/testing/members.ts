// Fixtures of members and invitations of a Lembaga, for server and browser tests.
import type { components } from "@aksara/api-client";
import type { MemberRow, SentInvitation } from "#lib/features/tenants/members.server.ts";

type Role = components["schemas"]["PortalRole"];

const uuid = (n: string) => `0197b1c2-0000-7000-8000-${n.padStart(12, "0")}`;
const slug = (name: string) => name.toLowerCase().replaceAll(" ", ".");

export const memberRow = (
  n: string,
  name: string,
  roles: Role[],
  more: Partial<MemberRow> = {},
): MemberRow => ({
  id: uuid(n),
  name,
  email: `${slug(name)}@example.test`,
  roles,
  joined_at: "2026-12-31T03:00:00Z",
  version: 1,
  own: false,
  ...more,
});

export const invitationRow = (n: string, email: string, roles: Role[]): SentInvitation => ({
  id: uuid(n),
  email,
  roles,
  inviter_name: "Budi Santoso",
  expires_at: "2027-01-07T03:00:00Z",
});
