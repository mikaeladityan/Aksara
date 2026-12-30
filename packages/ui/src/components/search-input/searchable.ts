const DELAY = 300;
const MAX = 100;

/** Why a typed text is not sent to the server yet. An empty text has no problem. */
export function searchProblem(text: string): string | undefined {
  const trimmed = text.trim();
  if (!trimmed) return undefined;
  if ([...trimmed].length > MAX) return `Maksimal ${MAX} karakter`;
  if (!/[\p{L}\p{N}]{3}/u.test(trimmed)) return "Ketik minimal 3 huruf atau angka";
  return undefined;
}

export function isSearchable(text: string): boolean {
  return text.trim() !== "" && searchProblem(text) === undefined;
}

/** `later` sends 300 ms after the last call; `now` sends at once. An unsendable text sends nothing. */
export function createSearcher(send: (text: string | undefined) => void) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const cancel = () => clearTimeout(timer);
  const now = (text: string) => {
    cancel();
    if (!searchProblem(text)) send(text.trim() || undefined);
  };
  const later = (text: string) => {
    cancel();
    timer = setTimeout(() => now(text), DELAY);
  };
  return { now, later, cancel };
}
