# Entered Numbers and Never Losing User Work

Read this before you build anything the user types into and submits: a form, a create or edit
dialog, a decision dialog with a reason, a field that takes a quantity or an amount. Both
sections come from reviews of generated pages that looked right and still lost or corrupted
what the user entered.

## Contents

1. Parsing entered numbers (rules and the tested parser)
2. Never lose user work (Cancel and Escape, locking while saving, the five outcomes)

## 1. Parsing entered numbers

Quantities, amounts, and prices. The formatting rules (`patterns-and-states.md` §10) assume a valid number; get one first:

- Parse in the UI locale before you format. Take the decimal and group symbols, the minus sign, and the digits from `Intl.NumberFormat(locale).formatToParts()` (Indonesian: `1.200` = 1200, `12,5` = 12.5; English: the reverse; `en-IN` groups `12,34,567`; `de-CH` uses `1'234`; French uses a narrow no-break space, and a plain space is accepted). Accept plain digits too. Do not hard-code "groups of three".
- A group symbol is valid only where the locale puts it: the typed integer part must equal `Intl.NumberFormat(locale, { useGrouping: "always" }).format(n)`. So `1.200` is 1200 in Indonesian, and `1.2` is rejected for a whole quantity instead of becoming 12.
- Reject, never convert: a decimal for a whole quantity, `12..50`, `1.2.3`, mixed symbols (`1,234.56` in an Indonesian UI), misplaced group symbols, more decimals than the field allows (Numeric Input rejects digits beyond its precision), a sign the field does not allow, a value outside its range. Never strip separators and read what is left.
- Signs and limits belong to the field, not the parser: a quantity is usually a non-negative whole number; an adjustment or a balance can be negative ([Numeric Input](docs/ui-elements/numeric-input.md) accepts signs). Set whole-number, sign, range, and precision per field, and check them on Save too.
- Keep the user's entry visible with an Error value state and a message that says how to fix it ("Enter a whole number of bottles, such as 1.200"; use the locale's own example). An invalid value "remains visible" with an error state ([Numeric Input](docs/ui-elements/numeric-input.md), [Step Input](docs/ui-elements/step-input.md)). Format the value (grouping, currency decimals) only after it parses.
- Save never runs on an unparsed or reformatted guess: validate on Save as well ([Form Field Validation](docs/ui-elements/form-field-validation.md)).

A tested reference parser (copy it, or use the project's own locale-aware parser). It returns `{ ok: true, value, exact }` or `{ ok: false, reason }` with `reason` one of `empty`, `malformed`, `negative`, `fraction`, `precision`, `min`, `max`, `toolarge`; map each reason to a message. `exact` is the value as a decimal string at the field's scale (`"1234.50"`): send that for money, because a JS number holds only 15-16 significant digits. `toolarge` means more than 15 digits at the field's scale (999,999,999,999,999 whole, 9,999,999,999,999.99 with two decimals), because a JS number keeps only 15 exactly; a field that needs such values sends `exact` instead (it is returned with that reason). Limits are compared exactly, never after rounding; a limit with more decimals than the field is rounded inward (min up, max down), and `Infinity` means no limit. `min` and `max` come from the data contract or a written rule: never invent a business limit (the parser already rejects what a number cannot hold).

```js
function parseLocaleNumber(text, { locale, integer = false, allowNegative = false, maxFractionDigits = 2, min = null, max = null } = {}) {
  // Invisible direction marks that Intl puts around numbers in Arabic, Persian and Hebrew are not part of the value.
  const raw = String(text == null ? "" : text).replace(/[؜‎‏‪-‮⁦-⁩]/g, "").trim();
  if (!raw) return { ok: false, reason: "empty" };
  const parts = new Intl.NumberFormat(locale, { useGrouping: "always" }).formatToParts(-1234567.5);
  const symbol = (t) => (parts.find((p) => p.type === t) || {}).value;
  const group = symbol("group") || ",", decimal = symbol("decimal") || ".", minus = symbol("minusSign") || "-";
  const digit = new Map([...Array(10).keys()].map((d) => [new Intl.NumberFormat(locale, { useGrouping: false }).format(d), String(d)]));
  const space = /[   ]/, apostrophe = /['’ʼ]/; // deliberate spaces only, never a tab or a line break
  const sameGroup = (c) => c === group || (space.test(group) && space.test(c)) || (apostrophe.test(group) && apostrophe.test(c));
  const unify = (s) => s.replace(/[؜‎‏]/g, "").replace(/[   ]/g, " ").replace(/[’ʼ]/g, "'");
  // Sign: a leading "+", "-", U+2212 or the locale's minus sign. A minus needs a field that allows negatives.
  let body = raw, negative = false;
  if (body.startsWith(minus) || /^[-−]/.test(body)) {
    if (!allowNegative) return { ok: false, reason: "negative" };
    negative = true; body = body.slice(body.startsWith(minus) ? minus.length : 1);
  } else if (body[0] === "+") body = body.slice(1);
  // Characters: digits of any numbering system of the locale, its group and decimal symbols.
  let ascii = "", seenDecimal = false, grouped = false, typedInt = "";
  for (const c of body) {
    if (digit.has(c)) ascii += digit.get(c);
    else if (/[0-9]/.test(c)) ascii += c;
    else if (c === decimal && !seenDecimal) { seenDecimal = true; ascii += "."; continue; }
    else if (sameGroup(c) && !seenDecimal) grouped = true;
    else return { ok: false, reason: "malformed" };
    if (!seenDecimal) typedInt += c;
  }
  if (!/^\d+(\.\d+)?$/.test(ascii)) return { ok: false, reason: "malformed" };
  const [intPart, fracPart = ""] = ascii.split(".");
  // Group symbols only where this locale puts them (3;3 en-US/id-ID, 3;2 en-IN). Exact for any length (BigInt).
  if (grouped && unify(typedInt) !== unify(new Intl.NumberFormat(locale, { useGrouping: "always" }).format(BigInt(intPart)))) return { ok: false, reason: "malformed" };
  if (seenDecimal && integer) return { ok: false, reason: "fraction" };
  const fd = integer ? 0 : maxFractionDigits;
  if (fracPart.length > fd) return { ok: false, reason: "precision" };
  // Exact value as a decimal string at the field's scale; compare limits exactly, never after rounding.
  const scaled = BigInt(intPart + fracPart.padEnd(fd, "0")) * (negative ? -1n : 1n);
  // A limit at the field's scale, rounded inward (min up, max down). Any value this parser accepts is far below 1e20.
  const toScaled = (n, up) => { const c = n > 1e20 ? 1e20 : n < -1e20 ? -1e20 : Number(n), s = c.toFixed(fd), b = BigInt(s.replace(".", "")), r = Number(s); return r === c ? b : up ? (r < c ? b + 1n : b) : (r > c ? b - 1n : b); };
  if (min != null && scaled < toScaled(min, true)) return { ok: false, reason: "min" };
  if (max != null && scaled > toScaled(max, false)) return { ok: false, reason: "max" };
  const abs = (scaled < 0n ? -scaled : scaled).toString().padStart(fd + 1, "0");
  const exact = (scaled < 0n ? "-" : "") + (fd ? abs.slice(0, -fd) + "." + abs.slice(-fd) : abs);
  // A JS number keeps any 15 digits exactly; beyond that two entries could become the same number.
  if ((scaled < 0n ? -scaled : scaled).toString().length > 15) return { ok: false, reason: "toolarge", exact };
  return { ok: true, value: Number(exact), exact };
}
```

Sources: [Numbers](docs/foundations/best-practices/ui-elements/formatting/formatting-numbers.md), [Numeric Input](docs/ui-elements/numeric-input.md), [Step Input](docs/ui-elements/step-input.md), [Form Field Validation](docs/ui-elements/form-field-validation.md)

## 2. Never lose user work

Fiori asks for a data loss warning when *Cancel* or in-app navigation would drop unsaved data. Apply the same intent everywhere the user typed something:

- **Unsaved** means different from the saved values. Changing a value and back again is not a change: no warning.
- ***Cancel* and Escape** on an edit form, create dialog, or page ask before discarding entered data (quick confirmation popover at *Cancel*, or a data loss message box). Escape that closes an edit dialog behaves like *Cancel*; a nested editor (popover, combo box list) handles Escape first. Put initial focus on the safe choice (keep editing), not the discarding one (skill standard; the WAI-ARIA dialog pattern advises the least destructive action for irreversible steps).
- **Text typed into a decision dialog** (a rejection reason, a comment) is never lost by accident. Take a snapshot of it whenever the dialog closes, by any path: *Cancel*, Escape, submit, an error, an unknown outcome, a conflict. Restore it when the dialog reopens, unless the user explicitly confirmed discarding it (skill standard). Fiori lets a partial-edit dialog revert object fields to their saved values on *Cancel* without a message; that exception covers object fields, not a reason or comment the user wrote.
- **While a save or decision runs**, lock what was submitted without losing keyboard focus: set the busy state on the form or dialog (`aria-busy="true"`) and make the submitted fields read-only; on the button the user pressed, use `aria-disabled="true"` and ignore further presses instead of `disabled`, because disabling the focused control drops focus to the page (WCAG 2.4.3). With the kit, `FioriKit.busy(form, true)` does all of this (`css-kit.md` §6). What is saved must match what the user sees. Unlock only when the outcome is known.
- **Focus after the outcome:** on success, focus stays where it was or moves to the object's next logical step; on an error, to the first field in error or the message; when a dialog closes, by the user or by code, focus returns to the control that opened it (or, if that control is gone, to the next logical one), never to `<body>`.
- **The write must be able to fail.** The function that stores data rejects (throws) when the write fails: wrap `localStorage.setItem`, IndexedDB, or `fetch` and rethrow, check `response.ok`, and update the in-memory copy only after the write succeeded. Saying "Saved" requires a write that reported success; reading the stored value back is a cheap check for device storage.
- **Whole-record saves carry the version** they were edited from (an ETag sent as `If-Match`, or a version field). A mismatch is a *conflict* (below), never a silent overwrite of someone else's change.
- **Verify the recovery contract.** A record version supports conflict detection. Operation identity, deduplication and status lookup each need service support. In a plan, mark any missing capability as an integration dependency. On an unconfirmed write retain the submission, explain the uncertainty and use the supported reconciliation or escalation path. If none is documented, leave recovery open and prevent a second write.
- **Retry needs an identity.** Give each submission an operation ID (an idempotency key, or the client-generated ID of the object being created) and send the same ID again on retry, so the server applies it at most once. Find out whether a lost operation happened by that ID or the object's ID, never by whether it shows in a filtered list.
- **Five outcomes, never one "failed":**
  - *Field validation* (the server rejects values): put the messages on the fields (value state, message popover with links to the fields, "Last Action: Save" for messages without a field); the user corrects and saves again. Never a generic "try again".
  - *Rejected* (permission, a business rule, storage full): nothing changed; message box with the reason; keep the entries; offer retry only if retrying can help.
  - *Partly done* (several items): one result dialog with a message view: a summary line ("3 of 5 transfers were approved") and one specific message per item that was not processed; retry only those ([Processing Multiple Items](docs/foundations/best-practices/global-patterns/messaging/processing-multiple-items.md)). A single item gets a message box.
  - *Unknown* (timeout, connection lost after sending, no answer): the change may have been applied. Keep the operation "pending", say the result could not be confirmed, and look it up by its ID. Applied → treat as success. Not applied (confirmed by the server) → offer retry with the same operation ID. Still unknown (the lookup failed too) → keep it pending, keep the entries, and offer to check again, not to submit again. Never say "unchanged".
  - *Conflict*: two different cases. **Outdated draft** (the draft lock expired and another user started editing): Fiori's error "<Object> cannot be saved. A more recent version is available. Any changes you didn't save were discarded." [*Close*], said only when that discard really happened. **Version conflict without drafts** (someone saved first): keep the user's changes on screen, say who changed the object and when, show the current values, and let the user review and save again ("This purchase order was changed by Dewi Lestari at 10:42. Your changes are still here; review the current values, then save."). In both cases keep a typed reason or comment.
- **No backend yet** (sample data in memory, device storage, an API that does not exist): for the writes the task includes, the stand-in behaves like the backend it stands for, behind the functions the real calls will replace, so the swap changes no screen. Build no create, update, or delete that the task does not ask for.
  - *IDs are never reused.* A new object gets an ID no object has had: an ID generated on the client (`crypto.randomUUID()`), or a counter that only grows, stored with the data and read and written in one step with the new row. Never the row count plus one or the highest remaining ID plus one: after a delete, both hand the deleted object's ID to the next object, and a link, an open page, or a pending lookup of the old one then finds the new one. Check it once: create, delete that object, create again, and compare the two IDs.
  - *A stand-in for a server save* is asynchronous and can reject and can lose its answer after the change was applied (a test switch is enough). Build the rejected and the unknown outcome in the UI now, and let the stand-in answer "was this operation applied?" by the operation's ID: the object's current values alone do not say whose change they are.
  - *A save that is meant to stay on the device* has no unknown outcome once its write has reported back (`setItem` returned or threw; the IndexedDB transaction completed or failed). Handle the failure, say in the report that no outcome can be unknown there, and name the function where a server call, with the unknown-outcome handling, would go.
- Browser back, refresh, and tab close can only show the native browser prompt (`beforeunload`).

Sources: [Message Handling – Data Loss Warning](docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Partial Edit – Data Loss Message](docs/foundations/best-practices/global-patterns/object-handling/manage-parts-of-an-object.md), [Global Flow](docs/foundations/best-practices/global-patterns/object-handling/manage-objects-with-the-global-flow.md), [Busy Handling](docs/foundations/best-practices/ui-elements/busy-handling.md), [Message Box](docs/ui-elements/message-box.md), [Message Popover](docs/ui-elements/message-popover.md)
