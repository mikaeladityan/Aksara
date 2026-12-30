/*
 * fiori-hooks.ts: announcements and unsaved-changes protection for React apps (sap-fiori skill kit).
 * No imports besides React.
 */
import * as React from "react"

let region: HTMLElement | null = null

/**
 * Announce a dynamic change to screen readers (Fiori's Invisible Message): result counts after filtering,
 * deletions, refreshes. One polite live region that exists before the first message, so the first announcement is
 * not lost. A toast that is itself announced (sonner) needs no second announcement.
 */
export function announce(text: string, politeness: "polite" | "assertive" = "polite") {
  if (typeof document === "undefined") return
  if (!region || !region.isConnected) {
    region = document.createElement("div")
    region.setAttribute("data-fiori", "live-region")
    region.setAttribute("aria-live", "polite")
    region.setAttribute("aria-atomic", "true")
    Object.assign(region.style, { position: "absolute", width: "1px", height: "1px", margin: "-1px", padding: "0",
      overflow: "hidden", clipPath: "inset(50%)", whiteSpace: "nowrap", border: "0" })
    document.body.appendChild(region)
  }
  const r = region
  r.setAttribute("aria-live", politeness)
  r.textContent = ""
  // A short delay so the same text twice in a row is announced again.
  window.setTimeout(() => { r.textContent = text }, 50)
}

/** Create the live region at start-up (call once in the app root), so the first announcement is heard. */
export function useAnnouncer() {
  React.useEffect(() => { announce("") }, [])
}

/**
 * Warn before the page unloads (reload, close, external link) while there are unsaved changes.
 * "dirty" means different from the saved values, not "touched". In-app navigation needs the router's own blocker
 * too (TanStack Router useBlocker, React Router useBlocker) with the same data-loss dialog the Cancel button uses.
 */
export function useUnsavedChanges(dirty: boolean) {
  React.useEffect(() => {
    if (!dirty) return
    const onBeforeUnload = (e: BeforeUnloadEvent) => { e.preventDefault(); e.returnValue = "" }
    window.addEventListener("beforeunload", onBeforeUnload)
    return () => window.removeEventListener("beforeunload", onBeforeUnload)
  }, [dirty])
}
