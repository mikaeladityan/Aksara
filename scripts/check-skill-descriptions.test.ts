import { expect, test } from "bun:test";

import { descriptionErrors, readDescription, readSkillDescriptions } from "./check-skill-descriptions";

const skill = (description: string) => `---
name: demo
description: '${description}'
---

# Demo
`;

test("readDescription reads the quoted description of the frontmatter", () => {
    expect(readDescription(skill("Use it when it''s needed."))).toBe("Use it when it's needed.");
});

test("readDescription returns null without a description", () => {
    expect(readDescription("---\nname: demo\n---\n")).toBeNull();
});

test("descriptionErrors accepts a description of exactly 1024 characters", () => {
    expect(descriptionErrors({ edge: "x".repeat(1024) })).toEqual([]);
});

test("descriptionErrors names a missing and an over-long description", () => {
    const errors = descriptionErrors({ short: "ok", long: "x".repeat(1025), none: null });
    expect(errors).toEqual(["long: description has 1025 characters (max 1024)", "none: no description"]);
});

test("descriptionErrors names an empty or blank description", () => {
    expect(descriptionErrors({ empty: "", blank: "  " })).toEqual([
        "empty: no description",
        "blank: no description",
    ]);
});

test("descriptionErrors names a total over the budget", () => {
    const many = Object.fromEntries(Array.from({ length: 40 }, (_, i) => [`s${i}`, "x".repeat(300)]));
    expect(descriptionErrors(many)).toEqual(["total: 12000 description characters (max 11000)"]);
});

test("every skill in the repo has a description inside the budget", () => {
    expect(descriptionErrors(readSkillDescriptions(".agents/skills"))).toEqual([]);
});
