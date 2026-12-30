export type Theme = "light" | "dark" | "system";

/** The theme that the class of <html> names. No class means "Ikuti sistem". */
export function themeOfClass(classes: string): Theme {
  const names = classes.split(/\s+/);
  if (names.includes("dark")) return "dark";
  return names.includes("light") ? "light" : "system";
}
