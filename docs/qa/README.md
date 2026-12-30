# QA reports

One report per branch: `docs/qa/<YYYY-MM-DD>-<topic>.md`, from `docs/qa/template.md`. The `QA` position
writes it (`docs/team.md`). It is the final review of all work, before the end stop.

## When a report is required

| Mode | Tier | Required when |
|---|---|---|
| `team` | Standard, Full | Always |
| `solo` | Standard, Full | An endpoint, a screen, or a form changes. The agent fills it; the user signs the black box part |
| Any | Fast, Bug | Not required. The plan mini `## Record` holds the output |

A required report that does not exist blocks `branch-finish`.

The UAT phase (`docs/testing/browser-ui.md`) gives the evidence for the screens. Link its report and
cite its cases in the black box table; do not run or describe the same case twice.

## Black box

Test from the outside, without the code. Derive every case from an `AC` row of the module README:

- the main case, and negative cases with the expected message or status;
- boundary cases: minimum, maximum, zero, empty list, long text, date edges;
- permission per role: allowed, refused (403 or hidden action), and no session;
- the loading, empty, and error states of the screen.

A case is `PASS` only when evidence checks every clause of its expected result. Never put a password,
token, cookie, or reset link in the evidence.

## White box

Read the diff, the tests, and the security evidence. Derive every row from a `BR` row and the changed
functions: both sides of each business condition, every error path, rollback, and locks. Quote the exact
test name. A BR without a test is a `FAIL`.

## Result

- A finding has an ID `Q<n>`, a severity, an owner position, and a status.
- `PASS`: every row is `PASS`, and no high or medium finding is open.
- `PENDING` (solo mode only): only the black box sign-off of the user is missing.
- A `FAIL` goes back to the owner position. QA does not fix code.
