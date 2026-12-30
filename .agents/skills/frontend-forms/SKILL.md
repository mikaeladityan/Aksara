---
name: frontend-forms
description: 'Forms with Superforms + Zod 4 + SvelteKit form actions: schema that satisfies the DTO, server validation, 422/409 mapping, sheets, reason dialogs, unsaved changes, stale version, Idempotency-Key. Use for create, edit, login, or confirm forms — "bikin form", "validasi", "error server tidak muncul", "double submit".'
---

# Frontend — Forms and Mutations

Rules: FF01–FF08, FS01, FS07, FS09, FS10, DS-O01–O06, DS-M01, DS-M07. Read `frontend-dev-flow` first.
Working code: `../frontend-dev-flow/templates/app/src/` → `lib/features/divisions/components/division-form.svelte`, `lib/server/form.ts`.

## 1. Schema

```ts
export const divisionForm = z.object({
    name: z.string().trim().min(1, "Isi nama divisi.").max(100, "Maksimal 100 karakter."),
}) satisfies z.ZodType<components["schemas"]["CreateAdminDivisionRequest"]>;
```

Use the DTO field names. Each message says how to fix the value. A price, total, score, owner, or
Tenant id is never a field.

## 2. Form action

```ts
// +page.server.ts
export const actions = {
    createDivision: async (event) => {
        await requireOperation(event, "POST /admin/divisions");
        const form = await superValidate(event, zod4(divisionForm));
        if (!form.valid) return fail(422, { form });
        try {
            await createDivision(event, form.data);
        } catch (cause) {
            return failForm(form, cause, event.locals.requestId); // field errors, or one form message
        }
        return message(form, { type: "success", text: "Divisi disimpan." });
    },
} satisfies Actions;
```

- The permission check comes first: anyone can post to an action (FS01).
- `failForm` maps 422 details to fields, a known code to its Indonesian text, and the rest to the
  generic text. It rethrows a SvelteKit `redirect` and `error`.
- A redirect result means "no result": show no success toast.

## 3. Component

- `superForm(data, { validators: zod4Client(divisionForm), resetForm: false, invalidateAll: false })`. The default of
  `invalidateAll` runs every load again after each save.
- MUST give a form that starts from a record its own id, for example `rename-division-<id>`: Superforms fills a form from the page data form with the same id (L005).
- MUST NOT set `novalidate` on a Superforms form: Superforms then skips its own check in the browser (L003). An email field has
  `type="text" inputmode="email"`, so the browser shows no bubble of its own.
- `<form method="POST" {@attach fromAction(enhance)}>` with `fromAction` from `svelte/attachments`. `use:enhance` is deprecated, and the
  check fails on it.
- A form with a number or a nested value sets `dataType: "json"`, or `version` arrives as text.
- Two forms on one page: give each `superForm` its own `id`, and each action a name (`?/create`, `?/edit`).
- Fields come from `@aksara/ui`: label, control, message, `aria-invalid`, and the required mark.
- On success: toast, invalidate the related keys here and in the other tabs (FD10), close the sheet. On failure: keep the input, show the
  `Alert` above the submit button, and move the focus to it or to the first wrong field.
- While `$submitting`, the submit button is disabled with a spinner. The handler also ignores a second
  submit: a disabled button alone is not a guard.
- A password field is never filled from data. After a success, reset the form.

## 4. Special cases

| Case | Pattern |
|---|---|
| Create or edit, at most 8 fields | right `Sheet`; the form mounts while the sheet is open |
| Changed form closes | "Buang perubahan?" with "Buang" and "Batal" (`beforeNavigate` for a page) |
| A choice from another module | the reference combobox and its options endpoint (`rbac`); never the list of that module |
| Reason needed | `AlertDialog` with one required "Alasan" field and the action as its button |
| The record changes while the form is open | banner of DS-M09; the draft stays (`live-updates`) |
| 409 `stale_version` | keep the draft and its `version`; "Muat ulang" is the only way to take the new row |
| 409 `invalid_state` | refetch the page data, disable the confirm button, offer "Muat ulang" |
| S11 mutation | `const key = crypto.randomUUID()` once per form instance, in a hidden field; a retry sends it again |
| Answer lost | uncertain outcome, never "gagal" (DS-M07); "Kirim Ulang" sends the same key |

## Check

- [ ] Works with the keyboard and with a slow network.
- [ ] Tests: invalid input, no session, no key, 422 on a field, 409 as a message, 500 as generic text.
- [ ] An S11 form has a test that a retry sends the same key.
