import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

type Job = { needs?: string | string[]; if?: string | boolean };
type Workflow = { jobs: Record<string, Job> };

const STATUS_FUNCTION = /\b(always|cancelled|failure|success)\(\)/;

function needsOf(job: Job): string[] {
    if (job.needs === undefined) return [];
    return Array.isArray(job.needs) ? job.needs : [job.needs];
}

function ancestorsOf(jobs: Record<string, Job>, name: string): Set<string> {
    const seen = new Set<string>();
    const stack = [...needsOf(jobs[name] ?? {})];
    while (stack.length > 0) {
        const next = stack.pop() as string;
        if (seen.has(next)) continue;
        seen.add(next);
        stack.push(...needsOf(jobs[next] ?? {}));
    }
    return seen;
}

/**
 * Jobs that GitHub skips when an indirect ancestor is skipped. A job with no status function in
 * `if:` gets an implicit `success()`, and a skipped job anywhere up the chain makes that false.
 * A direct need is excluded: the job sees its result through `needs.<job>`, so skipping with it
 * is a choice (`backend` and `frontend` skip with `changes`). An indirect one is invisible.
 */
export function jobsSkippedWithAncestor(workflow: Workflow): string[] {
    const { jobs } = workflow;
    return Object.keys(jobs).filter((name) => {
        const direct = new Set(needsOf(jobs[name] ?? {}));
        const hasConditionalAncestor = [...ancestorsOf(jobs, name)].some(
            (ancestor) => !direct.has(ancestor) && jobs[ancestor]?.if !== undefined,
        );
        if (!hasConditionalAncestor) return false;
        return !STATUS_FUNCTION.test(String(jobs[name]?.if ?? ""));
    });
}

const parse = (yaml: string): Workflow => Bun.YAML.parse(yaml) as Workflow;

test("a job below a conditional job has a status function in its own if", () => {
    const workflow = parse(readFileSync(".github/workflows/ci.yml", "utf8"));

    const offenders = jobsSkippedWithAncestor(workflow);

    expect(
        offenders,
        `jobs skipped when an ancestor is skipped (add !cancelled() or always() to their if): ${offenders.join(", ")}`,
    ).toEqual([]);
});

test("the rule flags a job below a status-function job and accepts it with !cancelled()", () => {
    const chain = (cIf: string) => `
jobs:
  a:
    if: github.event_name == 'push'
    runs-on: ubuntu-latest
  b:
    needs: a
    if: always()
    runs-on: ubuntu-latest
  c:
    needs: [b]
    if: ${cIf}
    runs-on: ubuntu-latest
`;

    expect(jobsSkippedWithAncestor(parse(chain("needs.b.result == 'success'")))).toEqual(["c"]);
    expect(jobsSkippedWithAncestor(parse(chain("${{ !cancelled() && needs.b.result == 'success' }}")))).toEqual([]);
});
