import { readFileSync } from "node:fs";
import { describe, expect, test } from "vitest";

const css = readFileSync(new URL("./styles.css", import.meta.url), "utf8");

/** The declarations of the first block that starts with this selector. */
function tokens(selector: RegExp): Record<string, string> {
  const block = selector.exec(css)?.[1] ?? "";
  return Object.fromEntries(
    [...block.matchAll(/--([a-z-]+):\s*(#[0-9a-fA-F]+)\s*;/g)].map((m) => [m[1], m[2]]),
  );
}

const light = tokens(/^:root\s*\{([^}]*)\}/m);
const dark = tokens(/^\.dark\s*\{([^}]*)\}/m);
const system = tokens(/:root:not\(\.light\)\s*\{([^}]*--background[^}]*)\}/);

type Rgb = [number, number, number];

function rgb(theme: Record<string, string>, name: string): Rgb {
  const hex = theme[name];
  if (!hex) throw new Error(`missing token --${name}`);
  return [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)) as Rgb; // reason: three parts
}

/** `top` at `alpha` over `bottom`, as the browser paints a tint. */
const over = (top: Rgb, bottom: Rgb, alpha: number): Rgb =>
  top.map((c, i) => c * alpha + (bottom[i] ?? 0) * (1 - alpha)) as Rgb; // reason: three parts

function luminance(color: Rgb): number {
  const [r, g, b] = color.map((c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  }) as Rgb; // reason: three parts
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: Rgb, b: Rgb): number {
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return ((high ?? 0) + 0.05) / ((low ?? 0) + 0.05);
}

const SURFACE_PAIRS = [
  ...["foreground", "muted-foreground"].flatMap((text) =>
    ["background", "card", "muted"].map((surface) => [text, surface] as const),
  ),
  ...[
    "card",
    "popover",
    "primary",
    "secondary",
    "accent",
    "destructive",
    "sidebar",
    "success",
    "warning",
    "info",
  ].map((surface) => [`${surface}-foreground`, surface] as const),
];
const STATUS = ["success", "warning", "info", "destructive"];

describe.each([
  ["light", light],
  ["dark", dark],
])("%s theme", (_, theme) => {
  test.each(SURFACE_PAIRS)("%s on %s is at least 4.5:1", (text, surface) => {
    expect(contrast(rgb(theme, text), rgb(theme, surface))).toBeGreaterThanOrEqual(4.5);
  });

  test.each(STATUS)("%s text on card and on its own tint is at least 4.5:1", (status) => {
    const text = rgb(theme, status);
    const card = rgb(theme, "card");
    expect(contrast(text, card)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(text, over(text, card, 0.1))).toBeGreaterThanOrEqual(4.5);
  });

  test.each(["input", "ring"])("%s on card and background is at least 3:1", (border) => {
    expect(contrast(rgb(theme, border), rgb(theme, "card"))).toBeGreaterThanOrEqual(3);
    expect(contrast(rgb(theme, border), rgb(theme, "background"))).toBeGreaterThanOrEqual(3);
  });
});

test("the system theme holds the same values as .dark", () => {
  expect(Object.keys(dark).length).toBeGreaterThan(0);
  expect(system).toEqual(dark);
});
