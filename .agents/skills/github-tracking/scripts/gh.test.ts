import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { findByTitle, headerComment, isTagTaken, uatAssetName, uatAssetsOf, uatMediaBytes } from "./gh";

test("findByTitle returns the number of an item with the same title", () => {
    const items = [
        { number: 3, title: "T: be" },
        { number: 7, title: "T: fe" },
    ];
    expect(findByTitle(items, "T: fe")).toBe(7);
    expect(findByTitle(items, "T: docs")).toBeNull();
});

test("findByTitle skips pull requests in the issues list", () => {
    const items = [{ number: 9, title: "T: be", pull_request: {} }];
    expect(findByTitle(items, "T: be")).toBeNull();
});

test("headerComment stops at the first line that is not a comment", () => {
    const source = "#!/usr/bin/env bun\n// usage line\n// second\n\nimport x from 'y';\n// internal note\n";
    expect(headerComment(source)).toBe("usage line\nsecond");
});

test("uatAssetName gives <topic>--<file> for a .webm or .png only (AC17)", () => {
    expect(uatAssetName("uat-phase", "/x/.uat/uat-phase/portal/results/ac3 video.webm")).toBe("uat-phase--ac3-video.webm");
    expect(uatAssetName("uat-phase", "shot.png")).toBe("uat-phase--shot.png");
    expect(() => uatAssetName("uat-phase", "trace.zip")).toThrow(".webm or .png");
    expect(() => uatAssetName("uat-phase", "report.html")).toThrow(".webm or .png");
    expect(() => uatAssetName("uat-phase", "results.json")).toThrow(".webm or .png");
    expect(() => uatAssetName("../x", "a.webm")).toThrow("topic");
    expect(() => uatAssetName("a--b", "a.webm")).toThrow("topic");
});

test("uatAssetsOf keeps only the assets of one topic, never a longer topic (AC15)", () => {
    const assets = [
        { id: 1, name: "uat-phase--a.webm" },
        { id: 2, name: "uat-phase-extra--b.webm" },
        { id: 3, name: "quota--c.webm" },
    ];
    expect(uatAssetsOf(assets, "uat-phase").map((a) => a.id)).toEqual([1]);
    expect(uatAssetsOf(assets, "uat-phase-extra").map((a) => a.id)).toEqual([2]);
    expect(uatAssetsOf(assets, "quota").map((a) => a.id)).toEqual([3]);
});

test("isTagTaken reads the 422 of a duplicate tag_name, the loser of a parallel create (code review r5 F1)", () => {
    const body = JSON.stringify({ message: "Validation Failed", errors: [{ resource: "Release", code: "already_exists", field: "tag_name" }] });
    expect(isTagTaken(422, body)).toBe(true);
    expect(isTagTaken(422, JSON.stringify({ message: "Validation Failed", errors: [{ code: "missing_field", field: "tag_name" }] }))).toBe(false);
    expect(isTagTaken(500, body)).toBe(false);
    expect(isTagTaken(422, "not json")).toBe(false);
});

const PNG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1]);
const WEBM = Buffer.from([0x1a, 0x45, 0xdf, 0xa3, 1]);

function uatRepo(): string {
    const root = mkdtempSync(join(tmpdir(), "gh-upload-"));
    mkdirSync(join(root, ".uat/x"), { recursive: true });
    mkdirSync(join(root, "docs/uat"), { recursive: true });
    return root;
}

test("uatMediaBytes reads a real PNG and WebM in the UAT folders", () => {
    const root = uatRepo();
    writeFileSync(join(root, ".uat/x/a.webm"), WEBM);
    writeFileSync(join(root, "docs/uat/a.png"), PNG);
    expect(uatMediaBytes(join(root, ".uat/x/a.webm"), root)).toEqual(WEBM);
    expect(uatMediaBytes(join(root, "docs/uat/a.png"), root)).toEqual(PNG);
});

test("uatMediaBytes refuses a file outside the UAT folders", () => {
    const root = uatRepo();
    writeFileSync(join(root, "a.png"), PNG);
    expect(() => uatMediaBytes(join(root, "a.png"), root)).toThrow("outside");
    expect(() => uatMediaBytes(join(root, ".uat/../a.png"), root)).toThrow("outside");
});

test("uatMediaBytes refuses a symlink and a symlinked folder", () => {
    const root = uatRepo();
    writeFileSync(join(root, "a.png"), PNG);
    symlinkSync(join(root, "a.png"), join(root, ".uat/x/link.png"));
    symlinkSync(root, join(root, ".uat/dir"));
    expect(() => uatMediaBytes(join(root, ".uat/x/link.png"), root)).toThrow("symlink");
    expect(() => uatMediaBytes(join(root, ".uat/dir/a.png"), root)).toThrow("outside");
});

test("uatMediaBytes refuses content that is not the named type", () => {
    const root = uatRepo();
    writeFileSync(join(root, ".uat/x/env.png"), "TOKEN_KEY=secret");
    writeFileSync(join(root, ".uat/x/b.webm"), PNG);
    expect(() => uatMediaBytes(join(root, ".uat/x/env.png"), root)).toThrow("not a");
    expect(() => uatMediaBytes(join(root, ".uat/x/b.webm"), root)).toThrow("not a");
});
