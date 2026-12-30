// A small stand-in for core-api, for the browser run only. It keeps the parts of the contract that the screens rely on.
type Row = {
  id: string;
  name: string;
  status: "active" | "inactive";
  version: number;
  position_count: number;
};

export function startMockApi(port = 0) {
  const rows = new Map<string, Row>();
  for (const [name, status, count] of [
    ["Keuangan", "active", 3],
    ["Operasional", "active", 12],
    ["Arsip", "inactive", 0],
  ] as const) {
    const id = crypto.randomUUID();
    rows.set(id, { id, name, status, version: 1, position_count: count });
  }
  const calls: string[] = [];
  const people: Record<string, { id: string; name: string; email: string; permissions: string[] }> =
    {
      writer: {
        id: "11111111-1111-4111-8111-111111111111",
        name: "Budi",
        email: "budi@example.com",
        permissions: ["admin_org:read", "admin_org:write"],
      },
      reader: {
        id: "22222222-2222-4222-8222-222222222222",
        name: "Rini",
        email: "rini@example.com",
        permissions: ["admin_org:read"],
      },
      nobody: {
        id: "33333333-3333-4333-8333-333333333333",
        name: "Tono",
        email: "tono@example.com",
        permissions: [],
      },
    };
  const fail = (status: number, code: string, details?: object[]) =>
    Response.json({ code, message: `internal text: ${code}`, details }, { status });

  const server = Bun.serve({
    port,
    async fetch(request) {
      const url = new URL(request.url);
      const key = `${request.method} ${url.pathname.replace(/[0-9a-f-]{36}/, "{id}")}`;
      calls.push(key);
      if (key === "POST /admin/auth/login") {
        const { email } = (await request.json()) as { email: string };
        const token = email.split("@")[0] ?? "";
        if (!people[token]) return fail(401, "invalid_credentials");
        return Response.json({ token, expires_at: new Date(Date.now() + 3_600_000).toISOString() });
      }
      const person = people[request.headers.get("authorization")?.replace("Bearer ", "") ?? ""];
      if (!person) return fail(401, "unauthorized");
      if (key === "POST /admin/auth/logout") return new Response(null, { status: 204 });
      if (key === "GET /admin/me") return Response.json(person);
      if (key === "GET /admin/divisions") {
        const status = url.searchParams.get("status");
        return Response.json({
          items: [...rows.values()]
            .filter((r) => !status || r.status === status)
            .sort((a, b) => a.name.localeCompare(b.name)),
          next_cursor: null,
        });
      }
      const row = rows.get(url.pathname.split("/").at(-1) ?? "");
      if (key === "GET /admin/divisions/{id}")
        return row ? Response.json(row) : fail(404, "not_found");
      if (!person.permissions.includes("admin_org:write")) return fail(403, "forbidden");
      const body = (await request.json()) as { name: string; version?: number };
      if (body.name === "Meledak") return fail(500, "internal");
      if ([...rows.values()].some((r) => r.name === body.name && r !== row))
        return fail(409, "name_taken");
      if (key === "POST /admin/divisions") {
        const id = crypto.randomUUID();
        rows.set(id, { id, name: body.name, status: "active", version: 1, position_count: 0 });
        return Response.json(rows.get(id), { status: 201 });
      }
      if (!row) return fail(404, "not_found");
      if (body.version !== row.version) return fail(409, "stale_version");
      rows.set(row.id, { ...row, name: body.name, version: row.version + 1 });
      return Response.json(rows.get(row.id));
    },
  });
  return { url: `http://127.0.0.1:${server.port}`, rows, calls, stop: () => server.stop(true) };
}
