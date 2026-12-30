/*
 * fiori-number.ts: locale number parsing and formatting for entered quantities and amounts (sap-fiori skill kit).
 * The same tested parser as references/input-and-saving.md §1, typed. Plain TypeScript, no imports.
 *
 *   const r = parseLocaleNumber(text, { locale: "id-ID", integer: true, min: 1 })
 *   if (!r.ok) setError(messageFor(r.reason))     // keep the entry visible with an Error value state
 *   else save({ quantity: r.value })              // money: send r.exact (a decimal string)
 */

export type ParseReason = "empty" | "malformed" | "negative" | "fraction" | "precision" | "min" | "max" | "toolarge"
export type ParseResult = { ok: true; value: number; exact: string } | { ok: false; reason: ParseReason; exact?: string }
export type ParseOptions = {
  locale: string
  /** Whole numbers only (quantities). */
  integer?: boolean
  allowNegative?: boolean
  maxFractionDigits?: number
  min?: number | null
  max?: number | null
}

export function parseLocaleNumber(text: unknown, { locale, integer = false, allowNegative = false, maxFractionDigits = 2, min = null, max = null }: ParseOptions): ParseResult {
  // Invisible direction marks that Intl puts around numbers in Arabic, Persian and Hebrew are not part of the value.
  const raw = String(text == null ? "" : text).replace(/[؜‎‏‪-‮⁦-⁩]/g, "").trim()
  if (!raw) return { ok: false, reason: "empty" }
  const parts = new Intl.NumberFormat(locale, { useGrouping: "always" }).formatToParts(-1234567.5)
  const symbol = (t: string) => (parts.find((p) => p.type === t) || { value: "" }).value
  const group = symbol("group") || ",", decimal = symbol("decimal") || ".", minus = symbol("minusSign") || "-"
  const digit = new Map([...Array(10).keys()].map((d) => [new Intl.NumberFormat(locale, { useGrouping: false }).format(d), String(d)]))
  const space = /[   ]/, apostrophe = /['’ʼ]/ // deliberate spaces only, never a tab or a line break
  const sameGroup = (c: string) => c === group || (space.test(group) && space.test(c)) || (apostrophe.test(group) && apostrophe.test(c))
  const unify = (s: string) => s.replace(/[؜‎‏]/g, "").replace(/[   ]/g, " ").replace(/[’ʼ]/g, "'")
  // Sign: a leading "+", "-", U+2212 or the locale's minus sign. A minus needs a field that allows negatives.
  let body = raw, negative = false
  if (body.startsWith(minus) || /^[-−]/.test(body)) {
    if (!allowNegative) return { ok: false, reason: "negative" }
    negative = true
    body = body.slice(body.startsWith(minus) ? minus.length : 1)
  } else if (body[0] === "+") body = body.slice(1)
  // Characters: digits of any numbering system of the locale, its group and decimal symbols.
  let ascii = "", seenDecimal = false, grouped = false, typedInt = ""
  for (const c of body) {
    if (digit.has(c)) ascii += digit.get(c)
    else if (/[0-9]/.test(c)) ascii += c
    else if (c === decimal && !seenDecimal) { seenDecimal = true; ascii += "."; continue }
    else if (sameGroup(c) && !seenDecimal) grouped = true
    else return { ok: false, reason: "malformed" }
    if (!seenDecimal) typedInt += c
  }
  if (!/^\d+(\.\d+)?$/.test(ascii)) return { ok: false, reason: "malformed" }
  const [intPart, fracPart = ""] = ascii.split(".")
  // Group symbols only where this locale puts them (3;3 en-US/id-ID, 3;2 en-IN). Exact for any length (BigInt).
  if (grouped && unify(typedInt) !== unify(new Intl.NumberFormat(locale, { useGrouping: "always" }).format(BigInt(intPart)))) return { ok: false, reason: "malformed" }
  if (seenDecimal && integer) return { ok: false, reason: "fraction" }
  const fd = integer ? 0 : maxFractionDigits
  if (fracPart.length > fd) return { ok: false, reason: "precision" }
  // Exact value as a decimal string at the field's scale; compare limits exactly, never after rounding.
  const scaled = BigInt(intPart + fracPart.padEnd(fd, "0")) * (negative ? -1n : 1n)
  // A limit at the field's scale, rounded inward (min up, max down). Any value this parser accepts is far below 1e20.
  const toScaled = (n: number, up: boolean) => {
    const c = n > 1e20 ? 1e20 : n < -1e20 ? -1e20 : Number(n), s = c.toFixed(fd), b = BigInt(s.replace(".", "")), r = Number(s)
    return r === c ? b : up ? (r < c ? b + 1n : b) : (r > c ? b - 1n : b)
  }
  if (min != null && scaled < toScaled(min, true)) return { ok: false, reason: "min" }
  if (max != null && scaled > toScaled(max, false)) return { ok: false, reason: "max" }
  const abs = (scaled < 0n ? -scaled : scaled).toString().padStart(fd + 1, "0")
  const exact = (scaled < 0n ? "-" : "") + (fd ? abs.slice(0, -fd) + "." + abs.slice(-fd) : abs)
  // A JS number keeps any 15 digits exactly; beyond that two entries could become the same number.
  if ((scaled < 0n ? -scaled : scaled).toString().length > 15) return { ok: false, reason: "toolarge", exact }
  return { ok: true, value: Number(exact), exact }
}

/** Amount with its currency in the UI locale. Intl sets the decimals per currency (IDR and JPY show none). */
export function formatAmount(value: number, currency: string, locale: string): string {
  return new Intl.NumberFormat(locale, { style: "currency", currency }).format(value)
}

/** Amount without the symbol (the ISO code goes in the object number's unit). */
export function formatAmountValue(value: number, currency: string, locale: string): string {
  const digits = new Intl.NumberFormat(locale, { style: "currency", currency }).resolvedOptions().maximumFractionDigits
  return new Intl.NumberFormat(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value)
}

export function formatQuantity(value: number, locale: string): string {
  return new Intl.NumberFormat(locale, { maximumFractionDigits: 3 }).format(value)
}

/**
 * Medium date (Fiori's default): "17 Agu 2023" in id-ID, "Aug 17, 2023" in en-US. A date-only string
 * ("2023-08-17") is a calendar day, not a moment: it shows that day in every time zone (new Date() reads it as UTC
 * midnight, which is the previous day west of UTC).
 */
export function formatDate(value: Date | string | number, locale: string): string {
  const dateOnly = typeof value === "string" && /^\d{4}-\d{2}-\d{2}$/.test(value)
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeZone: dateOnly ? "UTC" : undefined }).format(new Date(value))
}

/** The local calendar day as "YYYY-MM-DD" (today by default), for date-only fields. Never toISOString().slice(0, 10): that is the UTC day. */
export function toISODate(date: Date = new Date()): string {
  const two = (n: number) => String(n).padStart(2, "0")
  return `${String(date.getFullYear()).padStart(4, "0")}-${two(date.getMonth() + 1)}-${two(date.getDate())}`
}
