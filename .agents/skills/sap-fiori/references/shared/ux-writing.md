# Human Copywriter for Fiori

Use this built-in writing, humanizing and editing pass for Web and Android. For a small edit, apply it only to the affected text in context. Keep clear wording. A request for copy alone can be answered with the finished strings.

## Write for the person doing the work

Identify the role, the decision, the current state and what the control actually does. Check the handler, permissions or product brief before promising an outcome. Preserve approved business terms, status values, legal text and user data.

Follow the requested UI locale, then the project's language, then the user's language. Write idiomatically in each target language. Supply multiple versions only when in scope. Match the vocabulary, formality and rhythm of trusted screens or supplied samples for that audience. A frequent operator may recognize a document code immediately. A first-time requester may need the document name and who reviews it.

On Web and Android, cut marketing jargon. Replace unfamiliar technical shorthand with words the audience uses. Keep established business terms that help people identify the right record or action.

- **Indonesian** — Prefer direct verbs such as “Simpan draf” and “Ajukan untuk persetujuan”. For a confirmed save, shorten “Berhasil melakukan penyimpanan draf” to “Draf tersimpan”. Follow local casing and the project's form of address.
- **English** — Prefer concrete verbs and familiar nouns. Use the platform's capitalization rules. “Save Draft” and “Submit for Approval” describe different commitments.

## Refine the screen as a whole

Read the headline, subheadline and call to action together. Name the object or queue in the heading. Keep a subtitle only if it adds useful scope, timing or a next step. Start an action with the verb that predicts its effect. Keep standard controls like “Save” when the context is clear. A button that opens a review must not imply approval.

| Context | Generic draft | In context |
| --- | --- | --- |
| Approver's queue, button opens the selected invoice | Pusat produktivitas · Kelola pekerjaan Anda dengan mudah · Mulai | Faktur yang menunggu persetujuan · Tinjau faktur |
| Same invoice, requester's status after confirmed submission | All done! | Invoice {id} submitted for approval |
| Filtered list with a reset action | Tidak ada data · Klik di sini | Tidak ada faktur yang cocok dengan filter ini · Atur ulang filter |
| Form with a known minimum quantity | Invalid input | Enter a quantity of at least {min}. |

Use only facts and actions supported by this screen. For fields, keep a visible label and put any necessary hint or correction next to it. Check the message against the actual state.

| Situation | What the person needs to know |
| --- | --- |
| Empty list or no matches | Whether there is anything to work on or which filters to change. Offer creation only to eligible roles. |
| Invalid entry | Which field needs correction, what is accepted and which entries were kept. |
| Confirmation | The action, affected record or selection, and consequence. Match the confirmation button to the action. |
| Lost response | Whether the outcome is still unknown and how to check it safely. Reserve success wording for a confirmed result. |
| Handoff | What changed, who continues and where the original user can resume. |

Keep blocking problems visible until resolved. Announce results once, including after a layout change. Apply the [Web writing rules](../ux-writing.md) to browser controls. For native Android, use the app's string resources, plural forms and accessibility labels.

## Final copy check

Before returning any wording, silently edit it in context. Fix issues in the deliverable itself.

1. **Remove filler.** Could this heading or CTA fit an unrelated screen unchanged? Replace vague promises, hype (“seamless”, “solusi inovatif”), canned greetings and repeated explanations with a useful fact or cut them. Reread for stiff phrasing, awkward translations and shifts in tone.
2. **Check meaning.** Can this role tell what happened, what changes next and how to recover? Compare the action, confirmation and result. Preserve the distinction between saved, submitted, approved and unknown. Never invent an actor, deadline, recovery path or permission.
3. **Proofread and verify.** Check grammar, spelling, punctuation and terminology across states. Preserve localization keys, substitutions and plural forms. Check other uses of shared strings before editing. Keep visible labels in accessible names, retaining the action and object on compact layouts. For rendered work, check long localized values, wrapping, scaling and status meaning without color at the tightest affected width.
