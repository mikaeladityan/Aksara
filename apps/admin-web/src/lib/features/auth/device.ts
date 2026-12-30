// The order matters: Edge says "Chrome" too, and Chrome says "Safari" too.
const BROWSERS: [RegExp, string][] = [
  [/(Edg|EdgA|EdgiOS)\//, "Edge"],
  [/(Firefox|FxiOS)\//, "Firefox"],
  [/(Chrome|CriOS)\//, "Chrome"],
  [/Version\/.*Safari\//, "Safari"],
];
// Android says "Linux" too, and iOS says "like Mac OS X".
const SYSTEMS: [RegExp, string][] = [
  [/Windows/, "Windows"],
  [/Android/, "Android"],
  [/iPhone|iPad|iPod/, "iOS"],
  [/Macintosh/, "macOS"],
  [/Linux/, "Linux"],
];
/** Other browsers that also say "Chrome". */
const OTHERS = /(OPR|SamsungBrowser)\//;

const find = (list: [RegExp, string][], agent: string) =>
  list.find(([pattern]) => pattern.test(agent))?.[1];

/** "Chrome di macOS" for the session list. */
export function deviceName(userAgent: string | null | undefined): string {
  const agent = userAgent ?? "";
  const browser = OTHERS.test(agent) ? undefined : find(BROWSERS, agent);
  const system = find(SYSTEMS, agent);
  return browser && system ? `${browser} di ${system}` : "Perangkat tidak dikenal";
}
