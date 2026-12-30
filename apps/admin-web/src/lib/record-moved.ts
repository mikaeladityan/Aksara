/** BR23: the record changed under an open reason dialog. Its page reads it again, and the dialog only closes. */
export const recordMoved = (code: string | undefined) =>
  code === "invalid_state" || code === "stale_version";
