import { describe, expect, test } from "vitest";
import { deviceName } from "./device.ts";

const webkit = "AppleWebKit/537.36 (KHTML, like Gecko)";
const windows = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
const linux = "Mozilla/5.0 (X11; Linux x86_64)";
const android = "Mozilla/5.0 (Linux; Android 15; Pixel 9)";
const iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 19_0 like Mac OS X)";

describe("deviceName", () => {
  test.each([
    [`${mac} ${webkit} Chrome/141.0 Safari/537.36`, "Chrome di macOS"],
    [`${windows} ${webkit} Chrome/141.0 Safari/537.36 Edg/141.0`, "Edge di Windows"],
    [`${android} ${webkit} Chrome/141.0 Mobile Safari/537.36 EdgA/141.0`, "Edge di Android"],
    [`${iphone} ${webkit} Version/19.0 EdgiOS/141.0 Mobile/15E148 Safari/604.1`, "Edge di iOS"],
    [`${linux} Gecko/20100101 Firefox/144.0`, "Firefox di Linux"],
    [`${iphone} ${webkit} FxiOS/144.0 Mobile/15E148 Safari/605.1.15`, "Firefox di iOS"],
    [`${iphone} ${webkit} CriOS/141.0 Mobile/15E148 Safari/604.1`, "Chrome di iOS"],
    [`${mac} ${webkit} Version/19.0 Safari/605.1.15`, "Safari di macOS"],
    [`${android} ${webkit} Chrome/141.0 Mobile Safari/537.36`, "Chrome di Android"],
  ])("%s is %s", (agent, name) => {
    expect(deviceName(agent)).toBe(name);
  });

  test.each([
    [null],
    [undefined],
    [""],
    ["curl/8.7.1"],
    ["bun/1.4.5"],
    [`${windows} ${webkit} Chrome/141.0 Safari/537.36 OPR/125.0`],
    ["Mozilla/5.0 (PlayStation 5) AppleWebKit/605.1.15 (KHTML, like Gecko)"],
  ])("%s is unknown", (agent) => {
    expect(deviceName(agent)).toBe("Perangkat tidak dikenal");
  });
});
