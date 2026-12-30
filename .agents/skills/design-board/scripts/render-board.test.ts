import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { boardMermaid, planDependsErrors, sequenceMessageErrors, uatEvidence } from "./render-board";

const doc = (body: string) => ["# Flow", "", "```mermaid", body, "```", ""].join("\n");

test("a semicolon or a hash in a sequence message is an error with its line", () => {
    const text = doc(["sequenceDiagram", "    A->>B: lock the row; then update", "    B-->>A: entity #9"].join("\n"));

    const errors = sequenceMessageErrors("flow.md", text);

    expect(errors).toEqual([
        "flow.md:5: `;` in a sequence message ends the statement; use a comma",
        "flow.md:6: `#` in a sequence message starts an entity code; write it out",
    ]);
});

test("a note and every arrow form are checked", () => {
    const text = doc(
        ["sequenceDiagram", "    Note over A: one; two", "    A-)B: x; y", "    A--xB: ok", "    A->B: a#b"].join("\n"),
    );

    expect(sequenceMessageErrors("f.md", text).length).toBe(3);
});

test("clean messages, other diagram types, and text outside Mermaid pass", () => {
    const text = [
        "Plain prose; with a # sign.",
        doc(["sequenceDiagram", "    participant A as API", "    A->>B: lock, revoke, update"].join("\n")),
        doc(["flowchart TD", "    A[one; two] --> B"].join("\n")),
        "```rust\nlet a = 1; // #x\n```",
    ].join("\n");

    expect(sequenceMessageErrors("f.md", text)).toEqual([]);
});

test("board cards: every mermaid string is found with its path", () => {
    const board = { questions: [{ options: [{ mermaid: "sequenceDiagram\n  A->>B: x; y" }, { wireframe: "row" }] }] };

    const found = boardMermaid(board);
    const errors = found.flatMap(({ where, source }) => sequenceMessageErrors(where, `\`\`\`mermaid\n${source}\n\`\`\``));

    expect(found.map((f) => f.where)).toEqual(["board.questions[0].options[0].mermaid"]);
    expect(errors).toEqual([
        "board.questions[0].options[0].mermaid:3: `;` in a sequence message ends the statement; use a comma",
    ]);
});

test("tilde and long fences open a Mermaid block; a shorter fence does not close it", () => {
    const text = [
        "~~~mermaid",
        "sequenceDiagram",
        "    A->>B: one; two",
        "~~~",
        "````mermaid",
        "sequenceDiagram",
        "```",
        "    A->>B: three; four",
        "````",
        "```text",
        "A->>B: not mermaid; skip",
        "```",
    ].join("\n");

    expect(sequenceMessageErrors("f.md", text).map((e) => e.split(":")[1])).toEqual(["3", "8"]);
});

test("a fence line indented four spaces neither opens nor closes a block", () => {
    const text = ["```mermaid", "sequenceDiagram", "    ```", "    A->>B: five; six", "```", "    ```mermaid", "A->>B: x; y"].join("\n");

    expect(sequenceMessageErrors("f.md", text).map((e) => e.split(":")[1])).toEqual(["4"]);
});

test("plan Depends: a range or a note in the cell is an error with its line", () => {
    const plan = [
        "# Plan",
        "",
        "| # | Track | Layer | Files | Depends |",
        "|---|---|---|---|---|",
        "| T1 | be | x | `a` | – |",
        "| T2 | be | x | `b` | T1 |",
        "| T2b | fe | x | `c` | T1, T2 |",
        "| T3 | docs | x | `d` | T1–T2 |",
        "| T4 | docs | x | `e` | T3 (after review) |",
        "",
    ].join("\n");

    expect(planDependsErrors("p.md", plan)).toEqual([
        'p.md:8: Depends "T1–T2" is not a task id; list each id with commas',
        'p.md:9: Depends "T3 (after review)" is not a task id; list each id with commas',
    ]);
});

test("plan Depends: a plan without a task table has no error", () => {
    expect(planDependsErrors("p.md", "# Plan\n\nNo table.\n")).toEqual([]);
});

// A 1x1 PNG: the signature is what uatEvidence checks.
const PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64");

const uatFolder = () => {
    const root = mkdtempSync(join(tmpdir(), "uat-board-"));
    mkdirSync(join(root, "2026-11-02-topic"));
    writeFileSync(join(root, "2026-11-02-topic", "ac1.png"), PNG);
    writeFileSync(join(root, "2026-11-02-topic", "ac2.png"), PNG);
    return root;
};

test("uatEvidence embeds each relative PNG link of a UAT report once, in report order", () => {
    const root = uatFolder();
    const report = [
        "| AC1 | t | passed | [png](2026-11-02-topic/ac1.png) | [webm](https://example.test/v.webm) |",
        "| AC2 | t | passed | [390](2026-11-02-topic/ac2.png), [again](2026-11-02-topic/ac1.png) | – |",
    ].join("\n");

    const evidence = uatEvidence(join(root, "2026-11-02-topic.md"), report, root);

    expect(evidence.map((e) => [e.name, e.alt])).toEqual([
        ["2026-11-02-topic/ac1.png", "png"],
        ["2026-11-02-topic/ac2.png", "390"],
    ]);
    expect(evidence[0]?.dataUri.startsWith("data:image/png;base64,iVBORw0KGgo")).toBe(true);
});

test("uatEvidence refuses a link that leaves the UAT folder, a symlink, a missing file, or a non-PNG", () => {
    const root = uatFolder();
    const md = join(root, "r.md");
    writeFileSync(join(root, "2026-11-02-topic", "fake.png"), "not a png");
    symlinkSync("/etc/hosts", join(root, "2026-11-02-topic", "link.png"));

    expect(() => uatEvidence(md, "[x](../secret.png)", root)).toThrow("outside");
    expect(() => uatEvidence(md, "[x](/etc/x.png)", root)).toThrow("outside");
    expect(() => uatEvidence(md, "[x](2026-11-02-topic/link.png)", root)).toThrow("symlink");
    expect(() => uatEvidence(md, "[x](2026-11-02-topic/none.png)", root)).toThrow("not found");
    expect(() => uatEvidence(md, "[x](2026-11-02-topic/fake.png)", root)).toThrow("not a PNG");
});

test("uatEvidence refuses a PNG reached through a symlinked folder (review r1 s1 F1)", () => {
    const root = uatFolder();
    const outside = mkdtempSync(join(tmpdir(), "uat-outside-"));
    writeFileSync(join(outside, "secret.png"), PNG);
    symlinkSync(outside, join(root, "linked"));

    expect(() => uatEvidence(join(root, "r.md"), "[x](linked/secret.png)", root)).toThrow("outside");
});
