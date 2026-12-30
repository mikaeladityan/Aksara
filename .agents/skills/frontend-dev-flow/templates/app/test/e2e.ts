// The browser run of the example: real build, real Chromium, strict CSP. Run: bun run build && bun test/e2e.ts
import { AxeBuilder } from "@axe-core/playwright";
import { type BrowserContext, chromium, type Page } from "playwright";
import { startMockApi } from "./mock-api.ts";

const api = startMockApi();
const port = 5397;
const base = `http://localhost:${port}`;
const web = Bun.spawn(["bun", "build/index.js"], {
  env: {
    ...process.env,
    PORT: String(port),
    HOST: "127.0.0.1",
    ORIGIN: base,
    API_URL: api.url,
    ADMIN_BFF_SECRET: "e2e-only-secret-000000000000000000",
  },
  stdout: "pipe",
  stderr: "pipe",
});
const shots = process.env.SHOTS;
const failures: string[] = [];
const noise: string[] = [];
const check = (name: string, ok: unknown, detail: unknown = "") => {
  console.log(`${ok ? "ok  " : "FAIL"} ${name}${ok ? "" : ` -> ${JSON.stringify(detail)}`}`);
  if (!ok) failures.push(name);
};
for (let i = 0; i < 50; i += 1) {
  if (
    await fetch(`${base}/health`).then(
      (r) => r.ok,
      () => false,
    )
  )
    break;
  await Bun.sleep(100);
}

const browser = await chromium.launch();
const WAIT = 5_000;
async function signIn(who: string, options = {}): Promise<{ context: BrowserContext; page: Page }> {
  const context = await browser.newContext(options);
  context.on("console", (m) => {
    if (["error", "warning"].includes(m.type())) noise.push(m.text());
  });
  context.on("weberror", (e) => noise.push(String(e.error())));
  context.setDefaultTimeout(WAIT);
  const page = await context.newPage();
  await page.goto(`${base}/divisions`);
  await page.getByLabel("Email").fill(`${who}@example.com`);
  await page.getByLabel("Kata sandi").fill("rahasia-rahasia");
  await page.getByRole("button", { name: "Masuk" }).click();
  await page.waitForURL(`${base}/divisions`);
  return { context, page };
}
const bff = (page: Page) => {
  const seen: string[] = [];
  page.on("request", (r) => {
    if (r.url().includes("/bff/")) seen.push(r.url().replace(base, ""));
  });
  return seen;
};
const focused = (page: Page) =>
  page.evaluate(() => document.activeElement?.textContent?.trim() ?? "");
const row = (page: Page, name: string) => page.getByRole("row", { name: new RegExp(name) });

try {
  const { context, page } = await signIn("writer");
  check(
    "the sign-in returns to the page that was asked for",
    page.url() === `${base}/divisions`,
    page.url(),
  );
  check(
    "the page has a title",
    (await page.title()) === "Divisi · Aksara Admin",
    await page.title(),
  );

  const requests = bff(page);
  await page.reload();
  await row(page, "Keuangan").waitFor();
  check("the browser reuses the data that the server loaded", requests.length === 0, requests);

  await page.getByRole("button", { name: "Nonaktif" }).click();
  await row(page, "Keuangan").waitFor({ state: "detached" });
  check("a filter sends one request", requests.splice(0).length === 1);
  check("a filter keeps the focus", (await focused(page)) === "Nonaktif", await focused(page));
  check("a filter lives in the URL", page.url().includes("status=inactive"), page.url());
  await page.getByRole("button", { name: "Semua" }).click();
  await row(page, "Keuangan").waitFor();
  requests.splice(0);

  // R15, R16: a save must not split the cache or load everything again.
  await page.getByLabel("Nama divisi baru").fill("Pemasaran");
  await page.getByRole("button", { name: "Tambah" }).click();
  await row(page, "Pemasaran").waitFor();
  check("a save refreshes the list once", requests.splice(0).length === 1);
  await page.getByRole("button", { name: "Aktif", exact: true }).click();
  await page.waitForURL(/status=active/);
  await page.waitForTimeout(300);
  check("after a save, a filter still sends one request", requests.splice(0).length === 1);

  await page.getByLabel("Nama divisi baru").fill("");
  await page.getByRole("button", { name: "Tambah" }).click();
  await page.getByText("Isi nama divisi.").waitFor();
  check(
    "an empty name shows the text at the field",
    (await page.getByLabel("Nama divisi baru").getAttribute("aria-invalid")) === "true",
  );
  await page.getByLabel("Nama divisi baru").fill("Keuangan");
  await page.getByRole("button", { name: "Tambah" }).click();
  await page.getByText("Nama ini sudah dipakai.").waitFor();
  check(
    "a 409 keeps the input",
    (await page.getByLabel("Nama divisi baru").inputValue()) === "Keuangan",
  );
  await page.getByLabel("Nama divisi baru").fill("Meledak");
  await page.getByRole("button", { name: "Tambah" }).click();
  await page.getByText("Terjadi kesalahan di server. Coba lagi.").waitFor();
  check("a 500 shows no text of the API", !(await page.content()).includes("internal text"));

  // FD10, FD11: two tabs of one person.
  const second = await context.newPage();
  await second.goto(`${base}/divisions`);
  await row(second, "Keuangan").getByRole("button").click();
  await second.getByLabel("Nama divisi", { exact: false }).first().waitFor();
  const input = second.getByRole("dialog").getByLabel("Nama divisi");
  await input.fill("Draf saya");
  await page.goto(`${base}/divisions`);
  await row(page, "Keuangan").getByRole("button").click();
  await page.getByRole("dialog").getByLabel("Nama divisi").fill("Keuangan Pusat");
  await page.getByRole("button", { name: "Simpan" }).click();
  await row(page, "Keuangan Pusat").waitFor();
  await second.getByText("Data ini sudah berubah.").waitFor({ timeout: 5_000 });
  check("another tab shows the notice", true);
  check(
    "the notice keeps the draft and the focus",
    (await input.inputValue()) === "Draf saya" &&
      (await input.evaluate((el) => el === document.activeElement)),
  );
  await second.getByRole("button", { name: "Simpan" }).click();
  await second.getByRole("dialog").getByRole("alert").waitFor();
  check("a stale save is refused and the draft stays", (await input.inputValue()) === "Draf saya");
  await second.getByRole("dialog").getByRole("button", { name: "Muat ulang" }).click();
  check("'Muat ulang' takes the new record", (await input.inputValue()) === "Keuangan Pusat");
  await input.fill("Keuangan Utama");
  await second.getByRole("button", { name: "Simpan" }).click();
  await row(second, "Keuangan Utama").waitFor();
  await row(page, "Keuangan Utama").waitFor({ timeout: 5_000 });
  check("the list of the first tab follows", true);

  // Keyboard: Escape asks when there is a draft, and the focus returns to the trigger.
  const edit = row(second, "Keuangan Utama").getByRole("button");
  await edit.focus();
  await second.keyboard.press("Enter");
  await second.getByRole("dialog").getByLabel("Nama divisi").fill("x");
  await second.keyboard.press("Escape");
  await second.getByRole("alertdialog").waitFor();
  check("Escape with a draft asks first", await second.getByText("Buang perubahan?").isVisible());
  if (shots) await second.screenshot({ path: `${shots}/discard.png` });
  await second.getByRole("alertdialog").getByRole("button", { name: "Batal" }).click();
  await second.getByRole("dialog").getByRole("button", { name: "Batal" }).click();
  await second.getByRole("alertdialog").waitFor();
  check("'Batal' of the form asks too", true);
  await second.getByRole("button", { name: "Buang", exact: true }).click();
  await second.getByRole("dialog").waitFor({ state: "hidden" });
  await second.waitForTimeout(200);
  check(
    "the focus returns to the trigger",
    (await focused(second)) === "Ubah",
    await focused(second),
  );

  // Accessibility and layout in both sizes and themes.
  for (const [name, width, theme] of [
    ["phone-light", 390, "light"],
    ["desktop-dark", 1280, "dark"],
  ] as const) {
    await context.addCookies([{ name: "theme", value: theme, url: base }]);
    await page.setViewportSize({ width, height: 800 });
    await page.goto(`${base}/divisions`);
    await row(page, "Keuangan Utama").getByRole("button").click();
    await page.getByRole("dialog").waitFor();
    const sheet = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
      .analyze();
    if (shots) await page.screenshot({ path: `${shots}/${name}-sheet.png` });
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
    const list = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag22aa"])
      .analyze();
    const found = [...sheet.violations, ...list.violations].map(
      (v) => `${v.id}: ${v.nodes[0]?.html}`,
    );
    check(`no accessibility violation (${name})`, found.length === 0, found);
    check(
      `the page does not scroll sideways (${name})`,
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
    );
    check(
      `the server sets the theme (${name})`,
      (await page.locator("html").getAttribute("class")) === theme,
    );
    if (shots) await page.screenshot({ path: `${shots}/${name}.png` });
  }

  // One tab, two accounts: the second one must not see the cache of the first.
  const shared = await signIn("writer");
  await row(shared.page, "Keuangan Utama").waitFor();
  await shared.page.evaluate(() => Object.assign(window, { sameDocument: true }));
  const other = await shared.context.newPage();
  await other.goto(`${base}/divisions`);
  await other.getByText("Budi").waitFor();
  await shared.page.getByRole("button", { name: "Keluar" }).click();
  await shared.page.getByLabel("Email").waitFor();
  await other.getByLabel("Email").waitFor();
  check("a sign-out ends the other open tabs", (await other.getByText("Budi").count()) === 0);
  const calls = bff(shared.page);
  await shared.page.getByLabel("Email").fill("reader@example.com");
  await shared.page.getByLabel("Kata sandi").fill("rahasia-rahasia");
  await shared.page.getByRole("button", { name: "Masuk" }).click();
  await row(shared.page, "Keuangan Utama").waitFor();
  check(
    "signing out and in again keeps the document",
    await shared.page.evaluate(() => "sameDocument" in window),
  );
  check("the next account in the same tab loads its own data", calls.length === 1, calls);
  await shared.context.close();

  // The account changes while a tab of the old one stays open, without a sign-out that it could hear.
  const old = await signIn("writer");
  await old.page.getByText("Budi").waitFor();
  await old.context.addCookies([
    {
      name: "__Host-admin-session",
      value: "reader",
      url: base.replace("http:", "https:"),
      secure: true,
      httpOnly: true,
      sameSite: "Lax",
    },
  ]);
  await (await old.context.newPage()).goto(`${base}/divisions`);
  await old.page.getByText("Rini").waitFor();
  check("an open tab follows a new account", (await old.page.getByText("Budi").count()) === 0);
  await old.context.close();

  const system = await signIn("writer", { colorScheme: "dark" });
  check(
    "without a choice the page follows the system",
    (await system.page.evaluate(() => getComputedStyle(document.body).backgroundColor)) ===
      "rgb(11, 22, 38)",
  );
  await system.context.close();

  const reader = await signIn("reader");
  check(
    "a reader sees no edit and no form",
    (await reader.page.getByRole("button", { name: /Ubah|Tambah/ }).count()) === 0,
  );
  await reader.context.close();
  const nobody = await signIn("nobody");
  check(
    "a person without the key gets the 403 page",
    await nobody.page.getByRole("heading", { name: "Anda tidak punya akses" }).isVisible(),
  );
  await nobody.context.close();

  // Requests by hand: the checks of the server, not of the screen.
  const cookie = (who: string) => ({ cookie: `__Host-admin-session=${who}` });
  const post = (who: string | null, body: Record<string, string>, origin = base) =>
    fetch(`${base}/divisions?/create`, {
      method: "POST",
      redirect: "manual",
      headers: {
        ...(who ? cookie(who) : {}),
        origin,
        accept: "application/json",
        "x-sveltekit-action": "true",
      },
      body: new URLSearchParams(body),
    });
  const status = async (path: string, who?: string) => {
    const response = await fetch(base + path, {
      headers: { accept: "application/json", ...(who ? cookie(who) : {}) },
    });
    return [response.status, ((await response.json()) as { code?: string }).code];
  };
  check(
    "/bff without a session is 401",
    (await status("/bff/divisions")).join() === "401,unauthorized",
    await status("/bff/divisions"),
  );
  check(
    "/bff without the key is 403",
    (await status("/bff/divisions", "nobody")).join() === "403,forbidden",
    await status("/bff/divisions", "nobody"),
  );
  check(
    "/bff with a wrong id is 400",
    (await status("/bff/divisions/x", "writer")).join() === "400,bad_request",
    await status("/bff/divisions/x", "writer"),
  );
  check(
    "/bff with an unknown id is 404",
    (await status(`/bff/divisions/${crypto.randomUUID()}`, "writer")).join() === "404,not_found",
  );
  const before = api.calls.filter((c) => c.startsWith("POST /admin/divisions")).length;
  check("an action without the key is 403", (await post("reader", { name: "X" })).status === 403);
  check("an action without a session is 401", (await post(null, { name: "X" })).status === 401);
  check(
    "an action from another origin is 403",
    (await post("writer", { name: "X" }, "https://evil.test")).status === 403,
  );
  check(
    "no refused action reached the API",
    api.calls.filter((c) => c.startsWith("POST /admin/divisions")).length === before,
  );

  const head = await fetch(`${base}/login`);
  const csp = head.headers.get("content-security-policy") ?? "";
  check(
    "the page has a strict CSP",
    csp.includes("script-src 'self' 'nonce-") &&
      !csp.includes("unsafe-eval") &&
      !/style-src [^;]*unsafe-inline/.test(csp),
    csp,
  );
  check(
    "a page is not stored",
    head.headers.get("cache-control") === "no-store",
    head.headers.get("cache-control"),
  );
  // A refused save logs its status in the console of the browser. Everything else is a defect.
  const unexpected = noise.filter((text) => !/Failed to load resource/.test(text));
  check("the console is clean, CSP included", unexpected.length === 0, unexpected);
} catch (error) {
  failures.push("the run stopped");
  console.error(error);
} finally {
  await browser.close();
  web.kill();
  api.stop();
}
const log = await new Response(web.stdout).text();
check("the server log holds no email and no password", !/@example\.com|rahasia/.test(log));
const finished = log
  .trim()
  .split("\n")
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line) as { message: string; route?: string; status?: number })
  .filter((line) => line.message === "request finished");
check(
  "the server log has a JSON line with route and status for each request",
  finished.length > 50 &&
    finished.every((l) => l.route && l.status) &&
    finished.some((l) => l.route === "/bff/divisions/[id]" && l.status === 404),
  finished.length,
);
const crash = await new Response(web.stderr).text();
if (crash) console.log(`stderr of the server:\n${crash.slice(0, 2000)}`);
console.log(failures.length === 0 ? "e2e: all passed" : `e2e: ${failures.length} failed`);
process.exit(failures.length === 0 ? 0 : 1);
