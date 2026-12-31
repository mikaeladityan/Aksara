import { stringProperty } from "@aksara/web-core/record";
import { resolve } from "$app/paths";
import { TENANT_HOME } from "#lib/navigation.ts";

const FAILED = "Lembaga belum bisa diganti. Coba lagi.";

/** Makes `id` the active Lembaga. `changed` drops the old data and opens the page. Gives the text of a failure. */
export async function switchTenant(
  id: string,
  changed: (path: "/" | "/lembaga") => Promise<void>,
): Promise<string | null> {
  let response: Response;
  try {
    response = await fetch(resolve("/bff/active-tenant"), {
      method: "PUT",
      headers: { "content-type": "application/json", accept: "application/json" },
      body: JSON.stringify({ tenant_id: id }),
    });
  } catch {
    return FAILED;
  }
  if (response.status === 204) {
    await changed(TENANT_HOME);
    return null;
  }
  const body: unknown = await response.json().catch(() => null);
  // The list on screen is old.
  if (stringProperty(body, "code") === "not_a_member") await changed("/");
  return stringProperty(body, "message") ?? FAILED;
}
