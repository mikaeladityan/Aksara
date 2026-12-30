import { afterEach, expect, test, vi } from "vitest";
import { log } from "./log.ts";

afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

test.each(["info", "warn", "error"] as const)("%s writes one JSON line", (level) => {
  vi.useFakeTimers({ now: new Date("2026-12-30T10:45:00Z") });
  const write = vi.spyOn(console, level).mockImplementation(() => {});
  log(level, "api_failed", { status: 500, request_id: "r1" });
  expect(write).toHaveBeenCalledExactlyOnceWith(
    '{"time":"2026-12-30T10:45:00.000Z","level":"' +
      level +
      '","message":"api_failed","status":500,"request_id":"r1"}',
  );
});
