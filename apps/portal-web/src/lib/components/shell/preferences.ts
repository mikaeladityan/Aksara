import { toast } from "svelte-sonner";
import { resolve } from "$app/paths";

export type ThemeChoice = "light" | "dark" | "system";
export type Preferences = { theme?: ThemeChoice; sidebar?: "open" | "collapsed" };

export function currentTheme(): ThemeChoice {
  const { classList } = document.documentElement;
  if (classList.contains("dark")) return "dark";
  return classList.contains("light") ? "light" : "system";
}

function applyTheme(theme: ThemeChoice) {
  const { classList } = document.documentElement;
  classList.remove("light", "dark");
  if (theme !== "system") classList.add(theme);
}

async function save(body: Preferences): Promise<boolean> {
  try {
    const response = await fetch(resolve("/bff/preferences"), {
      method: "POST",
      headers: { "content-type": "application/json", accept: "application/json" },
      body: JSON.stringify(body),
    });
    return response.status === 204;
  } catch {
    return false;
  }
}

export async function saveSidebar(sidebar: "open" | "collapsed") {
  if (!(await save({ sidebar }))) toast.info("Pilihan tampilan tidak tersimpan.");
}

/** The page changes at once, and changes back when the server did not keep the choice. */
export async function chooseTheme(theme: ThemeChoice): Promise<ThemeChoice> {
  const before = currentTheme();
  applyTheme(theme);
  if (await save({ theme })) return theme;
  applyTheme(before);
  toast.info("Pilihan tampilan tidak tersimpan.");
  return before;
}
