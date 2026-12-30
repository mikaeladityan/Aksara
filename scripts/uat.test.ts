import { describe, expect, test } from "bun:test";

import { guardDatabaseUrl, uatMatrix } from "./uat";

describe("guardDatabaseUrl (AB1)", () => {
    test("accepts a database whose name has _uat_", () => {
        expect(guardDatabaseUrl("postgres://u@localhost:5432/aksara_dev_uat_uat_phase")).toBe(
            "aksara_dev_uat_uat_phase",
        );
    });

    test("refuses the dev database, a missing URL, and _uat_ outside the name", () => {
        expect(() => guardDatabaseUrl("postgres://u@localhost:5432/aksara_dev")).toThrow("_uat_");
        expect(() => guardDatabaseUrl(undefined)).toThrow("DATABASE_URL");
        expect(() => guardDatabaseUrl("postgres://x_uat_y@localhost:5432/aksara_dev")).toThrow("_uat_");
        expect(() => guardDatabaseUrl("postgres://u@localhost:5432/aksara_dev?app=_uat_")).toThrow("_uat_");
    });
});

const report = {
    suites: [
        {
            title: "smoke.spec.ts",
            file: "smoke.spec.ts",
            specs: [
                {
                    title: "AC9 an Internal Admin signs in",
                    ok: true,
                    tests: [{ status: "expected", results: [{ status: "passed", attachments: [{ name: "video", path: "/r/a/video.webm" }, { name: "screenshot", path: "/r/a/test-finished-1.png" }] }] }],
                },
                {
                    title: "AC2, AC3 two rows in one test",
                    ok: false,
                    tests: [{ status: "unexpected", results: [{ status: "failed", attachments: [] }] }],
                },
                {
                    title: "E11 a weak password is refused",
                    ok: true,
                    tests: [{ status: "expected", results: [{ status: "passed", attachments: [] }] }],
                },
            ],
            suites: [
                {
                    title: "nested",
                    file: "smoke.spec.ts",
                    specs: [
                        {
                            title: "AC4 inside a describe",
                            ok: true,
                            tests: [{ status: "skipped", results: [{ status: "skipped", attachments: [] }] }],
                        },
                    ],
                },
            ],
        },
    ],
};

describe("uatMatrix (AC5, AC13)", () => {
    test("one row per ACn tag, with the result and the media of its test", () => {
        const rows = uatMatrix(report);

        expect(rows).toEqual([
            { ac: "AC9", test: "AC9 an Internal Admin signs in", result: "passed", video: "/r/a/video.webm", screenshot: "/r/a/test-finished-1.png" },
            { ac: "AC2", test: "AC2, AC3 two rows in one test", result: "failed", video: null, screenshot: null },
            { ac: "AC3", test: "AC2, AC3 two rows in one test", result: "failed", video: null, screenshot: null },
            { ac: "untraced", test: "E11 a weak password is refused", result: "untraced", video: null, screenshot: null },
            { ac: "AC4", test: "nested › AC4 inside a describe", result: "skipped", video: null, screenshot: null },
        ]);
    });

    test("an untraced test never counts as a pass (negative)", () => {
        const rows = uatMatrix(report);
        expect(rows.filter((r) => r.result === "passed").map((r) => r.ac)).toEqual(["AC9"]);
    });
});

describe("uatMatrix tags from describe titles (code review s1 F1)", () => {
    test("a test inherits the ACn tags of its describe titles", () => {
        const nested = {
            suites: [
                {
                    title: "portal-auth.spec.ts",
                    specs: [],
                    suites: [
                        {
                            title: "AC7 profile",
                            specs: [
                                {
                                    title: "saves a change",
                                    tests: [{ status: "expected", results: [{ status: "passed", attachments: [] }] }],
                                },
                            ],
                        },
                    ],
                },
            ],
        };

        expect(uatMatrix(nested)).toEqual([
            { ac: "AC7", test: "AC7 profile › saves a change", result: "passed", video: null, screenshot: null },
        ]);
    });
});
