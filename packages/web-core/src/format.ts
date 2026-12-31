// FD08: a fixed locale and time zone, so server and browser render the same text.
const timeZone = "Asia/Jakarta";
const date = new Intl.DateTimeFormat("id-ID", {
  timeZone,
  day: "numeric",
  month: "short",
  year: "numeric",
});
const time = new Intl.DateTimeFormat("id-ID", { timeZone, hour: "2-digit", minute: "2-digit" });

/** "30 Des 2026". */
export const formatDate = (iso: string) => date.format(new Date(iso));

/** "30 Des 2026, 17.45". Joined here: the ICU versions do not agree on the separator. */
export function formatDateTime(iso: string): string {
  const at = new Date(iso);
  return `${date.format(at)}, ${time.format(at)}`;
}

/** A wait in minutes, rounded up, and never "0 menit". */
export function formatRelativeMinutes(seconds: number): string {
  return `${Math.max(1, Math.ceil(seconds / 60))} menit`;
}
