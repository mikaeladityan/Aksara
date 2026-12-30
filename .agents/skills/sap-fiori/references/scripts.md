# Scripts: mock up, inspect, inline

Run the browser inspector, including its mockup and walk modes, wherever its prerequisites below are installed, or use the runner a project assigns. The bundler runs locally without a browser. `<skill>` is the folder this skill is
installed in. The browser tools use the bundled `assets/` without npm dependencies.
They run the same under Bun: in a project that uses Bun, write `bun` where a command here says `node`.

| Script | Does | Needs |
|---|---|---|
| `scripts/inspect.mjs` | Renders a page in a real browser, measures Fiori and WCAG 2.2 rules, takes screenshots. Use `--mockup` to annotate the page plan for review. Use `--walk` to exercise the task and record what the page did | Node 22+ or Bun, and an installed Chrome, Edge, or Chromium |
| `scripts/inline-kit.mjs` | Makes a page that links the Fiori kit one self-contained HTML file | Node 18+ or Bun |
| `scripts/check-refs.mjs` | Checks relative links and headings offline. `--docs` checks both manifests and cached checksums. `--require-media` also requires every file. | Node 18+ or Bun |
| `scripts/media.mjs` | Returns local paths to selected Web and Android illustrations. | Node 22+ or Bun |

## Media on demand

When a design decision needs a visual, read the linked article first. For desktop, find the matching heading in [Web examples](web/visuals.md). For phone and tablet, use the relevant [Android article](mobile/docs/INDEX.md). Take the filename after `media/` from each relevant image link. Run the helper from the installed skill automatically. Use its absolute path when working in another project.

```sh
node <skill>/scripts/media.mjs web list-report-floorplan-sap-fiori-element.png
node <skill>/scripts/media.mjs android object-cell-01-5baa98da.png object-cell-03-78254af6.gif
```

Request only the illustrations needed for that decision. Each successful line reports `cached` or `downloaded` and a local path. Open that path in the appropriate viewer before describing a visual. The helper checks SHA-256 before reuse or storage. Reading Markdown by itself never downloads files.

Use `--offline` when network access is unavailable or unwanted. `SAP_FIORI_OFFLINE=1` also limits the helper to cached files. A full offline installation reads local files only. Skip the helper when the text marks an image as omitted. A missing file, failed request or checksum mismatch leaves that visual check pending. Continue with any verified paths and the local text. Do not substitute unverified downloads, fetch the full archive or change the installation mode.

## Contents

1. `inspect.mjs --mockup`: the annotated plan
2. `inspect.mjs`: the final check
3. Flags
4. Reading the report
5. `inline-kit.mjs`: one self-contained file
6. `inspect.mjs --walk`: the task in a browser
7. A page behind a login

## 1. `inspect.mjs --mockup`: the annotated plan

`node <skill>/scripts/inspect.mjs page.html --mockup`

- Input: a local HTML file or a URL, with the planned hierarchy marked as `data-level="1"`…`"4"`
  (at least the L1 title and the L2 main block and primary action).
- Output in `.fiori-inspect/` next to the page includes `mockup-<width>.png` at 390, 599, 600, 768, 1023, 1024 and 1280 px,
  annotated with the levels, the button types (E, S, T, A/R), and the focus order; the matching
  plain screenshots, `mockup-plain-*.png`; and a report of the rule violations already visible.
- A completed `--mockup` run exits 0 even when its report lists a FAIL: read the report, not the exit code.
- Declare button types with `data-button="emphasized|standard|ghost|transparent|accept|reject|attention"`
  on a non-kit button (the kit's `fk-btn--*` classes, UI5 `design`, and a shadcn Button's `data-variant` are read
  as well, also on a `Button asChild` link: `default` = Emphasized, `outline` and `secondary` = Standard, `ghost`
  and `link` = Transparent, `destructive` = Reject). The `--mockup` overlay and the `plan-button-type` and
  `emphasized-count` rules use it.
- A blueprint that asks for more than one frame (summary, object found, edit mode): run each frame into its
  own `--out` folder.

## 2. `inspect.mjs`: the final check

`node <skill>/scripts/inspect.mjs <page.html | http://localhost:5173/>`

- Input: a local HTML file, or the URL of a running app. It changes no project file; it writes its
  output folder (below).
- It checks widths 320, 390, 768, 1280, and 1440 (below 1024px as touch devices); a tab walk;
  dark, high-contrast, Windows forced-colors, and reduced-motion modes, when the page follows
  the OS; and text spacing. A full check uses all five widths by default. For [Fast changes](../SKILL.md#pick-the-path) a focused check is enough.
- Output, in `.fiori-inspect/` next to the page: `report.md`, `report.json`, and a screenshot
  per width and mode. The command prints the report and lists the screenshots.
- **Exit code 0 means no FAIL, 1 means at least one FAIL, and 2 means the inspection itself
  failed** (page did not load, no browser, server error, a flag without its value): fix that
  first, it is not a pass.
- A check that cannot finish (exit code 2) says where it stopped, as the pass and the step (`inspect failed at
  768px (taking the screenshot): …`). From its start, a check replaces this label's `report.md` and `report.json`
  with a record that it has no result: `failed` (`at`, `step`, `kind`, `message`) and the screenshots this run
  wrote. A finished check overwrites the record with its result, so a run that failed or was interrupted never
  leaves an earlier result behind as current. Reports of other labels stay. A command that stops before a
  check starts (a flag without its value, a page that is not there) prints its own message and writes no report,
  so an older report can still be in the folder. Only `inspect failed at …` or a result line belongs to this run.
- `kind` says what to do next: `page` (it could not be loaded) and `setup` (your `--setup` threw) are yours to
  fix; `browser` (it did not start or went away), `timeout`, `inspector`, and `interrupted` say nothing about the
  page, so rerun, and when the browser does not start, set `CHROME_PATH` to another Chrome, Edge, or Chromium.

## 3. Flags

- `--out DIR` writes the report and screenshots there instead (use a folder outside the
  project for an audit).
- `--label NAME` names the run's files (`page-NAME-1280.png`, `report-NAME.md`), so several
  states can share one `--out`.
- `--setup "JS"` runs in the page after every load, before measuring, to reach a state, for
  example `--setup "document.querySelector('#create').click()" --label create-dialog`.
- `--root DIR` is the folder served as the site root (default: the nearest folder with `.git`
  or `package.json`), so `../` links resolve.
- `--theme attr=value,…|none` adds explicit themes to check (`class=dark` adds a class, for example
  Tailwind's class-based dark mode). They are added to the themes detected from `data-theme` on
  `<html>` or `<body>`, never instead of them; `none` turns both off and the report says what was skipped.
- `--no-modes` and `--no-tab` skip the mode passes and the tab walk. The report's "Modes"
  line lists what was checked.
- `--widths 390,1280` checks only those widths and replaces the defaults. Mockups include both sides of the 600 and 1024 px transitions. Use the project boundaries when they differ.
- `--browser DIR` runs the check, the mockup run, or the walk in the browser that `--login` opened (§7).
- `--walk walk.json` performs the steps of a task instead of the checks, starting at the first of
  `--widths` (default 1280), and records what the page did after each (§6).
- `--keyboard` (with `--walk`) makes every click with Tab and Enter or Space instead of the pointer, and
  writes `walk-keyboard…` files beside the pointer run's. `--mockup`, `--theme`, `--no-modes`, and `--no-tab`
  do not combine with `--walk`.

## 4. Reading the report

This is the normal and the mockup report; the walk's is in §6.

- Fix each FAIL of yours and treat each WARN of yours as a problem unless you can defend it in one sentence.
  Whose a finding is (`workflow/verifying.md` §2): on a page that existed before and that you do not restructure, the run
  before your edit decides.
  - Keep that run apart from the later ones with `--label before`, on the same state (`--setup`) and with the
    same flags as the run after.
  - What it shows, apart from what you were asked to change, is an earlier finding: listed in the report, left
    as it is. Compare the count and the elements,
    not only the rule: a rule groups its elements and names the first few, so a count that grew holds a new
    finding, which is yours.
  - Without that run (the page could not be rendered before, or the change was already made), say so in the
    report; then only a finding that names what you changed is yours.
- The inspector serves the page from a local server, which can hide a missing file: check yourself that every
  asset the delivered page references exists next to it.
- Findings that need a human look are WARN, not FAIL: `redirected` (the page that was measured is not the one
  you asked for: its address is `landed` in report.json), `contrast-unknown`, `field-boundary-unknown`
  (background image or gradient), `focus-partly-obscured` and a covering layer that paints nothing,
  `ax-coverage` (accessibility tree unreadable or over 3000 controls).
- How it reads a page, so a finding (or none) means what you think:
  - A field is measured with its box. A wrapper that holds the input and its addons inside one border (shadcn's
    `InputGroup`; any box on the field's row that holds only that field, icons or buttons, and a short prefix or
    suffix) gives the field its boundary, and the wrapper's `:focus-within` ring is the field's focus indicator.
  - Focus styles are read at rest: a ring that fades in (`transition`) is measured when it has arrived. Only the
    controls of the tab order are taken to rest; animations elsewhere on the page keep their own time. A busy
    indicator that animates beside a control is not that control's focus cue.
  - With a modal dialog open (reached with `--setup`), the topmost layer is what is measured: a native modal
    `<dialog>`, or a `role="dialog"` or `"alertdialog"` with `aria-modal="true"` or with the rest of the page
    hidden around it (`aria-hidden`, `inert`: Radix and shadcn). A popover opened from the dialog belongs to it,
    and the page's own `h1` behind it still counts.
  - An invisible `::before` or `::after` hit area counts toward the target size as far as a press there really
    reaches the control (it is hit-tested, also below the fold and inside open shadow roots).
- A `kit-fallback` WARN means the page loaded a kit file from the skill's `assets/` because the
  project does not have it. It is expected before `inline-kit.mjs`; in a project build, copy the
  kit files or fix the `href`.
- Failures are per state. A stylesheet, script, or file that fails to load in any pass (a width, dark mode,
  a theme, text spacing) is reported with the pass that requested it, and `resources` in report.json lists
  every failure. A failed stylesheet or script is a FAIL on any origin, also a network error on a CDN
  (then check the connection and rerun): the measurements in that state do not describe the real page. "Not checked" lines in "Modes" list what a pass could not cover.
- The inspector accepts a page's `beforeunload` prompt and alerts, so unsaved-changes guards do
  not block the passes. Labels in any script get their own file names (non-ASCII labels get a
  hashed name); a run refuses to overwrite another label's files.
- What a report contains: never what a user typed. Element labels come from the accessible name, label
  text, placeholder, or name attribute, and never from a field's value, a textarea's text, or anything
  inside an editable element (also a name or column heading taken from one); an editor is named by
  structure ("div#notes (editable field)"). `--setup` appears only as "ran", and a failing setup
  reports only its error type. URLs in reports and errors have no query or fragment.

## 5. `inline-kit.mjs`: one self-contained file

`node <skill>/scripts/inline-kit.mjs page.html [--out other.html]` (default: rewrites the page)

- Input: an HTML page that links the kit files (`css-kit.md` §2). It looks for them next to the
  page first, then in the skill's `assets/`.
- Output: the page with the kit's CSS and JS inline and a hidden sprite holding only the icons
  it uses. Icons chosen in script are not visible in the markup; list them once in a comment
  so they are embedded: `<!-- icons: fk-icon-status-positive fk-icon-status-negative -->`.
- Failure: exit code 1 when the page is not found. Anything it could not inline is printed as
  a `warn:` line and left as it was (a missing kit file stays a link, an unknown icon name is
  listed), and it still exits 0: read its output, then inspect the result once more.

## 6. `inspect.mjs --walk`: the task in a browser

`node <skill>/scripts/inspect.mjs <page.html | URL> --walk walk.json [--keyboard] [--label NAME]`

- Input: the page and a walk file you write from the person's intended actions. `--setup`, `--root`, `--out`,
  `--label`, `--json`, and `--widths` (the first width sets the initial viewport) work as in §3; no rule checks run.
- It acts on the page as a person would: it submits, deletes, and accepts confirmations. Run it on a local file,
  a mock, or test data, never on live records, and on a running app only when the user agrees.

```json
{ "task": "Decide the open transfer requests",
  "steps": [
    { "wants": "Choose the request that is due first",
      "do": [ { "click": "#row-1 input[type=checkbox]" } ], "expect": [ { "text": "1 selected" } ] },
    { "wants": "Reject it with a reason",
      "do": [ { "click": "text=Reject" }, { "type": { "into": "label=Reason", "text": "Out of stock" } }, { "click": "text=Confirm" } ],
      "expect": [ { "gone": "1 selected" }, { "focus": "#requests" } ] } ] }
```

- Targets: a CSS selector, `text=Save` (the control with that name or visible text), or `label=Reason` (the
  field with that label); with several matches, the first visible one, one in an open modal dialog first.
- Actions: `click`; `type` (`into`, `text`, `clear`, default false); `press` (`"Enter"`, `"Escape"`, `"Shift+Tab"`);
  `select` (`in`, `option`: a native select); `wait` (ms, at most 10 s); `waitFor` (`text` or `gone`, `timeout`
  default 5 s, at most 30 s); `reload` (`true`; runs `--setup` again, so a setup that fills the form hides a lost
  draft); `network` (`"offline"`, `"slow"`, `"online"`, until changed); `dialog` (`"dismiss"` or `"accept"`);
  `eval` (JS, a last resort). The walk's conditions map to them: failure and slow to `network`, interrupted to `reload`.
- Use `{"resize": 768}` in a step's `do` list to change the browser width in CSS pixels without loading a new page or rerunning setup. The walk checks the layout viewport and records the width at the end of each step. Use separate steps to assert state on both sides of a breakpoint. Height and input stay as they were at launch. Run a separate touch walk for a different device profile. See the [purchase order walk](../assets/examples/walks/orders-responsive.json).
- A click is a mouse click (a tap for initial widths below 1024px) on a visible point of the target. It is performed when the click
  event reached the target, its label, or a part of it that is no other control; otherwise it fails, naming what was
  reached, `not found`, `hidden`, `disabled`, or `covered by` another element. `type` is performed when the field
  then holds the text. A failed action ends the walk: its expectations are not checked and later steps do not run.
- `--keyboard` (files `walk-keyboard…`, beside the pointer run's) reaches each target with Tab from where focus is,
  then presses Enter (Space on a checkbox, radio, or button). It fails when Tab does not reach the target or the key
  neither clicked it nor changed the page. `select` and date, time, colour, and range fields are set by script with
  input and change events, so they show reach, not the picker.
- Native dialogs (`alert`, `confirm`, `prompt`, leaving the page) are accepted unless the step has `{ "dialog":
  "dismiss" }` before the action that opens them; the report gives each dialog's message and the reply. Dialogs
  during the load or `--setup` are listed apart from the steps.
- Expectations, checked together for up to 3 s: `text` and `gone` (whole words, case ignored), `visible` and `hidden`
  (rendered, also off screen), `focus` (on or inside the target), `url` (the path contains; no query or fragment),
  `value` (`of`, `is`; `"checked"`, `"unchecked"`, or `"mixed"` for a checkbox), `count` (`of` a CSS selector, `is` a
  number of visible matches). A failed expectation does not stop the walk.
- Recorded after each step: the actions and what they reached; the time to settle (no DOM change for 300 ms and no
  fetch, XHR, or short timer the step started still running, at most 5 s: a heuristic, so check results with an
  expectation); where focus is; dialogs that opened or closed; new live-region text, flagged when only a screen reader
  gets it; text that appeared or went; whether the DOM or a field changed; native dialogs; page errors; failed
  requests; a URL change; a screenshot of the screen; and each expectation. Page errors, failed requests, and an
  unsettled step are listed first in the step and in the summary line. Give an action its own step when its
  feedback matters: a step is observed once, after its last action.
- Output, named like the normal run's files: `walk.md` (one row per step: the person wants to, did, observed,
  expectation, screenshot), `walk.json`, and `walk-01.png`, `walk-02.png`, … A rerun replaces them all. Open the screenshots.
- The summary says how many steps were performed and expectations held, and nothing more: a walk without
  expectations checks no outcome. **Exit code 0 means every action was performed and every expectation held (page
  errors and failed requests do not change it), 1 means an action failed or an expectation did not hold, and 2
  means the walk could not run** (no browser, the page did not load, a missing or invalid walk file, an unknown
  action or expectation, or the inspector could not perform an action; the report then says where).
- Text outputs never contain what was typed, a `value`'s `is`, an `eval` or `--setup` script, a field's value, or a
  URL's query or fragment; where the page echoes one it reads `[entered text]`. Text shorter than three characters,
  or that the page reformats, cannot be recognised. The screenshots show the screen, typed text included, as the
  normal run's do. What you write in the walk file (task, steps, targets, expected text) is reported as written.
- Out of reach: controls inside iframes and closed shadow roots, and new tabs or windows.
- It records what the interface did, which is evidence for the walk's Feedback column and its "Keyboard only" row.
  It does not judge whether the person would think of a step, notice a control, or understand a label: that stays
  your judgement in Try, Notice, and Connect.

## 7. A page behind a login

The inspector starts a browser nobody is logged in to, so a page that needs a login answers with the login page
or an error. Let the user log in, in a browser the inspector then uses:

1. Start `node <skill>/scripts/inspect.mjs <url> --login` in the background. It opens a browser window on that
   URL, with a fresh profile, and prints the folder of that profile. The browser is bound to the site of that URL.
2. Ask the user to log in in that window, to leave the browser open, and to tell you when they are in. Never ask
   for a password, and never put credentials into a command or a `--setup`.
3. Run the check, the mockup run, or the walk as usual, with `--browser "<folder>"` added, one run at a time.
   Each run opens its own tab in the logged-in browser and leaves the browser open, so several states and labels
   can follow. A page on another site is refused: it needs its own `--login`.
4. When you are done, run `node <skill>/scripts/inspect.mjs --close-browser "<folder>"`. It closes the browser and
   deletes the folder, and the login with it, also when the `--login` command is no longer running. The same
   happens when the user quits that browser; closing only its window is not enough on a Mac.

- **Check that the session carried over.** Look at the first screenshot before you trust a result. A sign-in
  screen, or a `redirected` WARN in the report, means the tab was not logged in: ask the user to log in again in
  that browser.
- **Whose view.** The runs see what that account sees. Name the account or role in the report. When the content
  depends on permissions, run the page again as another role, with a `--label` for each role so one report does
  not replace the other.
- **Acting as that person.** `--walk` and `--setup` act in the person's session, on whatever data that account
  reaches. Ask the user before a walk, and keep to test data (§6).
- **What the files show.** Screenshots and reports of a logged-in page can show real records. Write them with
  `--out` to a folder outside the project, and delete them when the work is done unless the user wants them kept.
- **Where to use it.** While that browser is open, other programs on the same machine can control it. Use it on
  the user's own machine and close it when you are done. `--login` warns when the address is plain http on
  another machine: pass that warning on before the user types a password.
- `no browser is open for …` means the browser was closed: start again at 1. Only a browser that `--login`
  opened is ever attached to, closed, or deleted.
- Without a person who can log in, report runtime behavior as unverified. Do not work around the login.
