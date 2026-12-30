/** One JSON line per event. No name, email, answer, token, or body (FS11). */
export function log(
  level: "info" | "warn" | "error",
  message: string,
  fields: Record<string, unknown>,
) {
  console[level](JSON.stringify({ time: new Date().toISOString(), level, message, ...fields }));
}
