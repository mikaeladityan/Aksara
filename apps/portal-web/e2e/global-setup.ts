import { checkDatabase } from "./db.ts";
import { checkMailpit } from "./mail.ts";

/** A wrong database or a missing service stops the run before the first test. */
export default async function globalSetup() {
  checkDatabase();
  await checkMailpit();
}
