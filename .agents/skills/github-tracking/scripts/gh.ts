#!/usr/bin/env bun
// Small GitHub REST client for the workflow skills. The repo does not install `gh`.
// Token: GH_TOKEN or GITHUB_TOKEN, else the git credential helper (`git credential fill`).
// Repo: the `origin` remote.
//
//   bun .agents/skills/github-tracking/scripts/gh.ts <command> [options]
//
// Commands:
//   labels ensure                                        create the track and job labels
//   milestone create --title <t> [--description <d>]     print the milestone number (reuses one with that title)
//   milestone close --number <n>
//   issue create --title <t> --body-file <f> --milestone <n> [--labels a,b]   print the number (reuses one with that title in the milestone)
//   issue tick --number <n> --task <T3>                  check "- [ ] T3 ..." in the body
//   issue close --number <n>
//   pr create --head <branch> --title <t> --body-file <f> [--draft] [--base <branch>]   print the PR url
//   pr checks --sha <sha>                                print check runs for a commit
//   pr view --number <n>                                 print head sha, merged, merge sha
//   branch restore --name <branch> --sha <sha>           recreate a deleted remote branch
//   setting auto-delete --value on|off                   delete_branch_on_merge
//   release ensure                                       print the id of the prerelease `uat-evidence` (creates it; safe to repeat or run in parallel)
//   release upload --topic <t> --file <f>                upload a .webm or .png as `<topic>--<file>`; print its URL
//   release assets --topic <t>                           print `<id> <name>` of each asset of the topic
//   release delete-asset --topic <t>                     delete every asset of the topic (closed, unmerged PR)
//   help                                                 print this list
//
// Every command except `help` needs the origin remote and a token. Track PRs in team mode pass
// --base <feature branch>; the final PR uses the default base main.

import { lstatSync, readFileSync, realpathSync } from "node:fs";
import { basename, extname, join, sep } from "node:path";
import { spawnSync } from "node:child_process";

const API = "https://api.github.com";

const fail = (message: string): never => {
    console.error(`gh.ts: ${message}`);
    process.exit(1);
};

const sh = (cmd: string, args: string[], input?: string): string => {
    // GIT_TERMINAL_PROMPT=0: never hang on a credential prompt in a non-interactive agent session.
    const result = spawnSync(cmd, args, {
        input,
        encoding: "utf8",
        env: { ...process.env, GIT_TERMINAL_PROMPT: "0" },
    });
    if (result.status !== 0) {
        fail(`${cmd} ${args.join(" ")} failed: ${result.stderr.trim()}`);
    }
    return result.stdout;
};

let cachedToken: string | null = null;
const token = (): string => {
    if (cachedToken) return cachedToken;
    const env = process.env.GH_TOKEN ?? process.env.GITHUB_TOKEN;
    if (env) {
        cachedToken = env;
        return env;
    }
    const out = sh("git", ["credential", "fill"], "protocol=https\nhost=github.com\n\n");
    const line = out.split("\n").find((l) => l.startsWith("password="));
    if (!line) fail("no token: set GH_TOKEN or store a GitHub credential in the git helper");
    cachedToken = (line as string).slice("password=".length);
    return cachedToken;
};

const repo = (): string => {
    const url = sh("git", ["remote", "get-url", "origin"]).trim();
    const match = url.match(/github\.com[:/](.+?)(?:\.git)?$/);
    if (!match) fail(`origin is not a GitHub remote: ${url}`);
    return (match as RegExpMatchArray)[1];
};

type Json = Record<string, unknown>;

type ApiOptions = { upload?: { type: string; data: Uint8Array }; allow?: number[] };

const api = async (method: string, path: string, body?: unknown, options: ApiOptions = {}): Promise<unknown> => {
    const { upload, allow = [] } = options;
    // An asset upload goes to the uploads host with a raw body; every other call sends JSON.
    const response = await fetch(upload ? path : `${API}${path}`, {
        method,
        headers: {
            Authorization: `Bearer ${token()}`,
            Accept: "application/vnd.github+json",
            "Content-Type": upload ? upload.type : "application/json",
            "User-Agent": "aksara-workflow",
        },
        body: upload ? upload.data : body === undefined ? undefined : JSON.stringify(body),
        signal: AbortSignal.timeout(upload ? 300_000 : 30_000),
    });
    const text = await response.text();
    // A status in `allow` is an answer the caller reads (for example a 422 of a duplicate tag).
    if (allow.includes(response.status)) return { status: response.status, text };
    if (!response.ok) fail(`${method} ${path} → ${response.status}: ${text.slice(0, 300)}`);
    return text ? JSON.parse(text) : null;
};

const opts = (argv: string[]): Record<string, string | true> => {
    const out: Record<string, string | true> = {};
    for (let i = 0; i < argv.length; i += 1) {
        const arg = argv[i];
        if (!arg.startsWith("--")) fail(`unexpected argument: ${arg}`);
        const key = arg.slice(2);
        const next = argv[i + 1];
        if (next === undefined || next.startsWith("--")) {
            out[key] = true;
        } else {
            out[key] = next;
            i += 1;
        }
    }
    return out;
};

const need = (o: Record<string, string | true>, key: string): string => {
    const v = o[key];
    if (typeof v !== "string") fail(`--${key} is required`);
    return v as string;
};

// Values that become URL path segments are validated before use, so an allow rule on a
// read-only subcommand cannot be turned into a request against another path.
const needNumber = (o: Record<string, string | true>, key: string): string => {
    const v = need(o, key);
    if (!/^\d{1,9}$/.test(v)) fail(`--${key} must be a positive integer`);
    return v;
};
const needSha = (o: Record<string, string | true>, key: string): string => {
    const v = need(o, key);
    if (!/^[0-9a-f]{7,40}$/i.test(v)) fail(`--${key} must be a git SHA`);
    return v;
};
const needRef = (o: Record<string, string | true>, key: string): string => {
    const v = need(o, key);
    if (!/^[A-Za-z0-9._\/-]{1,200}$/.test(v) || v.includes("..")) fail(`--${key} is not a valid branch name`);
    return v;
};

// Labels used by the issues. Colors follow docs/DESIGN.md (primary green, muted, warning).
const LABELS: Array<{ name: string; color: string; description: string }> = [
    { name: "track:contract", color: "344832", description: "Contract lock: migration, DTO, routes, openapi" },
    { name: "track:be", color: "167249", description: "Backend track" },
    { name: "track:fe", color: "8A5900", description: "Frontend track" },
    { name: "track:docs", color: "414B41", description: "Docs track" },
    { name: "job:feature", color: "E3EFE3", description: "Job type feature" },
    { name: "job:bugfix", color: "E7000B", description: "Job type bugfix" },
    { name: "job:hotfix", color: "E7000B", description: "Job type hotfix" },
    { name: "job:refactor", color: "CAD0CA", description: "Job type refactor" },
    { name: "job:chore", color: "CAD0CA", description: "Job type chore" },
    { name: "job:docs", color: "CAD0CA", description: "Job type docs" },
];

/** The usage text: the comment block at the top of the file, without later internal comments. */
export const headerComment = (source: string): string => {
    const lines: string[] = [];
    for (const line of source.split("\n")) {
        if (line.startsWith("#!")) continue;
        if (!line.startsWith("//")) break;
        lines.push(line.replace(/^\/\/ ?/, ""));
    }
    return lines.join("\n");
};

/**
 * Number of the item with this exact title, or null. Pull requests in the issues list are
 * skipped. A create command reuses the match, so a rerun after a timeout creates no duplicate.
 */
export const findByTitle = (items: Json[], title: string): number | null => {
    const hit = items.find((i) => i.title === title && i.pull_request === undefined);
    return hit ? Number(hit.number) : null;
};

// UAT evidence (ADR 0009): one published prerelease holds the videos and screenshots of every
// job. Only viewport media may leave .uat/; a trace, an HTML report, or a JSON result never does.
// It is published, not a draft: a published release owns its tag, so GitHub refuses a second
// create (422 `already_exists`) and `GET /releases/tags/<tag>` finds it. That lock is what
// keeps two parallel runs on one release (code review r5 F1).
const UAT_TAG = "uat-evidence";
const UAT_TOPIC = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const UAT_MEDIA: Record<string, string> = { ".webm": "video/webm", ".png": "image/png" };

const uatTopic = (topic: string): string => {
    if (!UAT_TOPIC.test(topic)) fail(`--topic must be kebab-case: ${topic}`);
    return topic;
};

/** The asset name `<topic>--<file>`: the double dash keeps topic `a` apart from topic `a-b`. */
export const uatAssetName = (topic: string, file: string): string => {
    if (!UAT_TOPIC.test(topic)) throw new Error(`topic must be kebab-case: ${topic}`);
    const name = basename(file).toLowerCase().replace(/[^a-z0-9.]+/g, "-");
    const ext = name.slice(name.lastIndexOf("."));
    if (!(ext in UAT_MEDIA)) throw new Error(`only a .webm or .png leaves .uat/: ${file}`);
    return `${topic}--${name}`;
};

const MEDIA_SIGNATURE: Record<string, Buffer> = {
    ".png": Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    ".webm": Buffer.from([0x1a, 0x45, 0xdf, 0xa3]),
};

/** The bytes of a UAT media file. An upload is public, so the path and the content are both checked. */
export const uatMediaBytes = (file: string, root: string): Buffer => {
    if (lstatSync(file).isSymbolicLink()) throw new Error(`${file} is a symlink; refusing to upload it`);
    const path = realpathSync(file);
    const base = realpathSync(root);
    const allowed = [join(base, ".uat") + sep, join(base, "docs", "uat") + sep];
    if (!allowed.some((dir) => path.startsWith(dir))) throw new Error(`${file} is outside .uat/ and docs/uat/`);
    const signature = MEDIA_SIGNATURE[extname(path).toLowerCase()];
    const bytes = readFileSync(path);
    if (!signature || !bytes.subarray(0, signature.length).equals(signature)) {
        throw new Error(`${file} is not a PNG or WebM file of its named type`);
    }
    return bytes;
};

/** The assets whose name starts with `<topic>--`. */
export const uatAssetsOf = <T extends { name: unknown }>(assets: T[], topic: string): T[] =>
    assets.filter((a) => String(a.name).startsWith(`${topic}--`));

/** True when a create answered 422 because the tag already has a release: another run won. */
export const isTagTaken = (status: number, text: string): boolean => {
    if (status !== 422) return false;
    try {
        const errors = (JSON.parse(text) as { errors?: { code?: string; field?: string }[] }).errors ?? [];
        return errors.some((e) => e.code === "already_exists" && e.field === "tag_name");
    } catch {
        return false;
    }
};

/** The UAT release by its tag, or null. A published release is found by tag at once. */
const getUatRelease = async (r: string): Promise<Json | null> => {
    const answer = (await api("GET", `/repos/${r}/releases/tags/${UAT_TAG}`, undefined, { allow: [404] })) as Json;
    return "status" in answer && answer.status === 404 ? null : answer;
};

/** `release ensure`: the UAT release, created as a published prerelease when it is missing. */
const ensureUatRelease = async (r: string): Promise<Json> => {
    const existing = await getUatRelease(r);
    if (existing) return existing;
    const created = (await api(
        "POST",
        `/repos/${r}/releases`,
        {
            tag_name: UAT_TAG,
            target_commitish: "main",
            name: "UAT evidence",
            body: "Videos and screenshots of UAT runs (docs/architecture/0009-uat-phase.md). Never a trace.",
            prerelease: true,
            make_latest: "false",
        },
        { allow: [422] },
    )) as Json;
    if ("status" in created && created.status === 422) {
        if (!isTagTaken(422, String(created.text))) fail(`POST /repos/${r}/releases → 422: ${String(created.text).slice(0, 300)}`);
        // A parallel run created it first; its release is the one.
        const winner = await getUatRelease(r);
        if (!winner) fail(`the ${UAT_TAG} tag exists but its release is not readable yet; run again`);
        return winner as Json;
    }
    return created;
};

/** The existing UAT release; fails when it is missing. Never creates one. */
const uatRelease = async (r: string): Promise<Json> => {
    const release = await getUatRelease(r);
    if (!release) fail(`no ${UAT_TAG} release; run \`gh.ts release ensure\` once first`);
    return release as Json;
};

const releaseAssets = async (r: string, id: unknown): Promise<Json[]> => {
    const out: Json[] = [];
    for (let page = 1; ; page += 1) {
        const batch = (await api("GET", `/repos/${r}/releases/${Number(id)}/assets?per_page=100&page=${page}`)) as Json[];
        out.push(...batch);
        if (batch.length < 100) return out;
    }
};

const usage = (): void => {
    console.log(headerComment(readFileSync(new URL(import.meta.url), "utf8")));
};

const escapeRegExp = (s: string): string => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

const main = async (): Promise<void> => {
    const [group, action, ...rest] = process.argv.slice(2);
    if (!group || group === "help" || group === "--help") {
        usage();
        return;
    }
    const o = opts(rest);
    const r = repo();

    switch (`${group} ${action}`) {
        case "labels ensure": {
            const existing = (await api("GET", `/repos/${r}/labels?per_page=100`)) as Json[];
            const names = new Set(existing.map((l) => l.name as string));
            for (const label of LABELS) {
                if (names.has(label.name)) continue;
                await api("POST", `/repos/${r}/labels`, label);
                console.log(`created label ${label.name}`);
            }
            console.log("labels ok");
            return;
        }
        case "milestone create": {
            const title = need(o, "title");
            const all = (await api("GET", `/repos/${r}/milestones?state=all&per_page=100`)) as Json[];
            const existing = findByTitle(all, title);
            if (existing !== null) {
                console.log(String(existing));
                return;
            }
            const m = (await api("POST", `/repos/${r}/milestones`, {
                title,
                description: typeof o.description === "string" ? o.description : "",
            })) as Json;
            console.log(String(m.number));
            return;
        }
        case "milestone close": {
            await api("PATCH", `/repos/${r}/milestones/${needNumber(o, "number")}`, { state: "closed" });
            console.log("closed");
            return;
        }
        case "issue create": {
            const labels = typeof o.labels === "string" ? o.labels.split(",").map((s) => s.trim()) : [];
            const title = need(o, "title");
            const milestone = needNumber(o, "milestone");
            const inMilestone = (await api(
                "GET",
                `/repos/${r}/issues?milestone=${milestone}&state=all&per_page=100`,
            )) as Json[];
            const existing = findByTitle(inMilestone, title);
            if (existing !== null) {
                console.log(String(existing));
                return;
            }
            const issue = (await api("POST", `/repos/${r}/issues`, {
                title,
                body: readFileSync(need(o, "body-file"), "utf8"),
                milestone: Number(milestone),
                labels,
            })) as Json;
            console.log(String(issue.number));
            return;
        }
        case "issue tick": {
            const number = needNumber(o, "number");
            const task = need(o, "task");
            if (!/^[TG]\d{1,3}$/.test(task)) fail("--task must be a task or gate id such as T3 or G1");
            const issue = (await api("GET", `/repos/${r}/issues/${number}`)) as Json;
            const body = String(issue.body ?? "");
            // Accepts a task id (T3) or a gate id (G1) from templates/issue-track.md.
            const pattern = new RegExp(`^- \\[ \\] ${escapeRegExp(task)}\\b`, "m");
            if (!pattern.test(body)) {
                if (new RegExp(`^- \\[x\\] ${escapeRegExp(task)}\\b`, "mi").test(body)) {
                    console.log(`already ticked ${task} in #${number}`);
                    return;
                }
                fail(`no checkbox for ${task} in issue #${number}`);
            }
            await api("PATCH", `/repos/${r}/issues/${number}`, { body: body.replace(pattern, `- [x] ${task}`) });
            console.log(`ticked ${task} in #${number}`);
            return;
        }
        case "issue close": {
            await api("PATCH", `/repos/${r}/issues/${needNumber(o, "number")}`, { state: "closed" });
            console.log("closed");
            return;
        }
        case "pr create": {
            const pr = (await api("POST", `/repos/${r}/pulls`, {
                head: needRef(o, "head"),
                base: typeof o.base === "string" ? needRef(o, "base") : "main",
                title: need(o, "title"),
                body: readFileSync(need(o, "body-file"), "utf8"),
                draft: o.draft === true,
            })) as Json;
            console.log(String(pr.html_url));
            return;
        }
        case "pr checks": {
            const d = (await api("GET", `/repos/${r}/commits/${needSha(o, "sha")}/check-runs`)) as Json;
            const runs = (d.check_runs as Json[]) ?? [];
            if (runs.length === 0) console.log("no check runs");
            for (const c of runs) console.log(`${c.name}: ${c.status} / ${c.conclusion}`);
            return;
        }
        case "pr view": {
            const pr = (await api("GET", `/repos/${r}/pulls/${needNumber(o, "number")}`)) as Json;
            const head = pr.head as Json;
            console.log(`head=${head.sha} merged=${pr.merged} merge_sha=${pr.merge_commit_sha ?? ""}`);
            return;
        }
        case "branch restore": {
            await api("POST", `/repos/${r}/git/refs`, {
                ref: `refs/heads/${needRef(o, "name")}`,
                sha: needSha(o, "sha"),
            });
            console.log(`restored ${needRef(o, "name")}`);
            return;
        }
        case "setting auto-delete": {
            const value = need(o, "value");
            if (value !== "on" && value !== "off") fail("--value must be on or off");
            await api("PATCH", `/repos/${r}`, { delete_branch_on_merge: value === "on" });
            console.log(`delete_branch_on_merge=${value === "on"}`);
            return;
        }
        case "release ensure": {
            console.log(String((await ensureUatRelease(r)).id));
            return;
        }
        case "release upload": {
            const topic = uatTopic(need(o, "topic"));
            const file = need(o, "file");
            let name = "";
            let data: Uint8Array = new Uint8Array();
            try {
                name = uatAssetName(topic, file);
                data = uatMediaBytes(file, join(import.meta.dir, "../../../.."));
            } catch (error) {
                fail(error instanceof Error ? error.message : String(error));
            }
            const release = await uatRelease(r);
            const base = String(release.upload_url).replace(/\{.*\}$/, "");
            const type = UAT_MEDIA[name.slice(name.lastIndexOf("."))] as string;
            const asset = (await api("POST", `${base}?name=${encodeURIComponent(name)}`, undefined, {
                upload: { type, data },
            })) as Json;
            console.log(String(asset.browser_download_url));
            return;
        }
        case "release assets": {
            const topic = uatTopic(need(o, "topic"));
            const release = await uatRelease(r);
            for (const a of uatAssetsOf(await releaseAssets(r, release.id), topic)) {
                console.log(`${a.id} ${a.name}`);
            }
            return;
        }
        case "release delete-asset": {
            const topic = uatTopic(need(o, "topic"));
            const release = await uatRelease(r);
            const assets = uatAssetsOf(await releaseAssets(r, release.id), topic);
            for (const a of assets) {
                await api("DELETE", `/repos/${r}/releases/assets/${Number(a.id)}`);
            }
            console.log(`deleted ${assets.length} asset(s) of ${topic}`);
            return;
        }
        default:
            fail(`unknown command: ${group ?? ""} ${action ?? ""}`);
    }
};

if (import.meta.main) {
    main().catch((error) => fail(error instanceof Error ? error.message : String(error)));
}
