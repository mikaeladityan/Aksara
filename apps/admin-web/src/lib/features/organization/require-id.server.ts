import { error } from "@sveltejs/kit";
import { z } from "zod";

/** A client id goes into the path of an API call only when it is a uuid (FS09). Anything else does not exist. */
export function requireId(id: string) {
  if (!z.uuid().safeParse(id).success) error(404, "Data tidak ditemukan.");
}
