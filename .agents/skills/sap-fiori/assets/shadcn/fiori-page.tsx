/*
 * fiori-page.tsx: a page layout after the Fiori dynamic page, for React + shadcn/ui + Tailwind CSS 4 (sap-fiori
 * skill kit).
 * Copy into the project (for example src/components/fiori/), next to fiori-shadcn.css. Imports: React, lucide-react,
 * the project's shadcn Button, Dialog and Tooltip, and cn from the project's utils alias (adjust the "@/" paths if
 * they differ). Tooltips use the Tooltip component, never a title attribute.
 *
 *   <FioriPage>
 *     <FioriPageHeader title="Purchase Requests" actions={…} expandLabel="…" collapseLabel="…"
 *       filters={{ label: "Filters", count: 2, closeLabel: "Close" }}>       (list report: the filter dialog on phones)
 *       …filter bar or header facets (collapsible header content)…
 *     </FioriPageHeader>
 *     <FioriPageContent>
 *       <FioriBlock title="Requests" count={12} actions={…} stickyToolbar>…table…</FioriBlock>
 *     </FioriPageContent>
 *     <FioriPageFooter messages={…}>…Save / Cancel…</FioriPageFooter>      (edit and create only)
 *   </FioriPage>
 *
 * What it does for you: one h1; header title bar and collapsible header content with a labelled toggle
 * (aria-expanded) inside the header; a sticky header (below an app bar of height --fiori-shell-h) that stops
 * sticking when it is taller than 60% of the room left in its scroll container after the app bar and the footer
 * (as Fiori stops pinning it); with `filters`, the list report's filters on phones (below 600px) in a full-screen
 * dialog opened by a header button that shows the number of active filters, as SAP shows no filter bar there; a
 * sticky footer toolbar padded above the home indicator and clear of landscape side
 * insets; and scroll-padding on the real scroll container from the measured app bar, header and footer, so the
 * browser scrolls keyboard focus clear of them (WCAG 2.4.11; tested in Chrome with the document scrolling, with a
 * sticky app bar, and with the page in its own scrolling element). The host's own scroll-padding comes back on
 * unmount. Texts are props: pass them in the UI language.
 *
 * What it does not do (list it under "Differences from Fiori"): the header content collapses with its toggle only,
 * never on scroll (Fiori's snap on scroll), and there is no pin button. While it fits the 60% rule the expanded header
 * stays sticky, which is how a pinned header behaves; Fiori offers no pin on phones, so start list reports collapsed
 * on M once data has loaded, and pass `filters` for phones (stack-mapping.md §6). Toolbar actions wrap instead of overflowing into a
 * "More" menu: keep a phone toolbar to two or three actions and put the rest in a DropdownMenu (stack-mapping.md §5).
 */
import * as React from "react"
import { ChevronDown, ChevronUp } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Dialog, DialogClose, DialogContent, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip"
import { cn } from "@/lib/utils"

/** Fiori's size S (phones): a viewport below 600px. False while rendering on a server, so a server-rendered page
 *  shows the bar in the header until it hydrates. (Hiding the bar with CSS below 600px instead would take keyboard
 *  focus off a field before the script can move it: see the effect in FioriPageHeader.) */
const SIZE_S = "(width < 600px)"
const watchSizeS = (onChange: () => void) => {
  const m = window.matchMedia(SIZE_S)
  m.addEventListener("change", onChange)
  return () => m.removeEventListener("change", onChange)
}
const isSizeS = () => window.matchMedia(SIZE_S).matches
const useSizeS = () => React.useSyncExternalStore(watchSizeS, isSizeS, () => false)

/** The nearest ancestor that scrolls vertically, else the document's scrolling element. */
function scrollParent(el: HTMLElement): HTMLElement {
  for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
    const oy = getComputedStyle(p).overflowY
    if ((oy === "auto" || oy === "scroll" || oy === "overlay") && p.scrollHeight > p.clientHeight) return p
  }
  return (document.scrollingElement as HTMLElement) || document.documentElement
}

const shown = (el: HTMLElement | null): el is HTMLElement => !!el && el.getClientRects().length > 0
const stuck = (style: CSSStyleDeclaration) => style.position === "sticky" || style.position === "fixed"

export function FioriPage({ className, ...props }: React.ComponentProps<"div">) {
  const ref = React.useRef<HTMLDivElement>(null)

  React.useLayoutEffect(() => {
    const page = ref.current
    if (!page) return
    let scroller: HTMLElement | null = null
    let saved: [string, string] = ["", ""] // the host's own inline scroll-padding, restored when the page lets go
    const ro = new ResizeObserver(() => measure())
    const release = () => {
      if (!scroller) return
      scroller.style.scrollPaddingTop = saved[0]
      scroller.style.scrollPaddingBottom = saved[1]
      if (scroller !== document.scrollingElement) ro.unobserve(scroller)
      scroller = null
    }
    const measure = () => {
      const next = scrollParent(page)
      if (next !== scroller) {
        release()
        scroller = next
        saved = [next.style.scrollPaddingTop, next.style.scrollPaddingBottom]
        if (next !== document.scrollingElement) ro.observe(next)
      }
      const header = page.querySelector<HTMLElement>(':scope > [data-fiori="page-header"]')
      const footer = page.querySelector<HTMLElement>(':scope > [data-fiori="page-footer"]')
      let bottom = 0
      if (shown(footer)) {
        const fs = getComputedStyle(footer)
        if (stuck(fs)) bottom = footer.offsetHeight + (parseFloat(fs.bottom) || 0)
      }
      // The visible height of the scroll container: the window for the document, else the element's own box.
      const visible = next === document.scrollingElement ? (window.visualViewport ? window.visualViewport.height : window.innerHeight) : next.clientHeight
      let top = 0
      if (shown(header)) {
        header.removeAttribute("data-scrolls")
        const hs = getComputedStyle(header)
        const shell = parseFloat(hs.top) || 0 // the app bar above the header (--fiori-shell-h)
        if (stuck(hs)) {
          // Taller than 60% of the room left after the app bar and the footer: the header scrolls with the page.
          const tooTall = header.offsetHeight > 0.6 * (visible - shell - bottom)
          header.toggleAttribute("data-scrolls", tooTall)
          top = shell + (tooTall ? 0 : header.offsetHeight)
        } else top = shell
      }
      page.style.setProperty("--fiori-sticky-top", `${top}px`)
      page.style.setProperty("--fiori-sticky-bottom", `${bottom}px`)
      next.style.scrollPaddingTop = `${top + 8}px`
      next.style.scrollPaddingBottom = `${bottom + 8}px`
    }
    const watch = () => {
      ro.disconnect()
      if (scroller && scroller !== document.scrollingElement) ro.observe(scroller)
      ro.observe(page)
      page.querySelectorAll<HTMLElement>(':scope > [data-fiori="page-header"], :scope > [data-fiori="page-footer"]').forEach((el) => ro.observe(el))
      measure()
    }
    const mo = new MutationObserver(watch)
    mo.observe(page, { childList: true })
    window.addEventListener("resize", measure)
    window.visualViewport?.addEventListener("resize", measure)
    watch()
    return () => {
      ro.disconnect()
      mo.disconnect()
      window.removeEventListener("resize", measure)
      window.visualViewport?.removeEventListener("resize", measure)
      release()
    }
  }, [])

  return <div ref={ref} data-fiori="page" className={cn("flex min-h-full flex-col bg-background", className)} {...props} />
}

type HeaderProps = Omit<React.ComponentProps<"section">, "title"> & {
  /** The page title: the plural object type for a list ("Purchase Requests"), the name or ID for one object. */
  title: React.ReactNode
  subtitle?: React.ReactNode
  /** shadcn Breadcrumb, above the title. */
  breadcrumbs?: React.ReactNode
  /** Key information next to the title (one key fact or status). */
  keyInfo?: React.ReactNode
  /** Global actions, right-aligned: Ghost/outline buttons, at most one Emphasized (default variant). */
  actions?: React.ReactNode
  /** One line under the title when the header content is collapsed (list report: the active filters). */
  summary?: React.ReactNode
  /** Header content (filter bar, facets) is the children; it collapses with the toggle (not on scroll). */
  expanded?: boolean
  defaultExpanded?: boolean
  onExpandedChange?: (expanded: boolean) => void
  /** Accessible names of the toggle, in the UI language ("Bentangkan Header" / "Ciutkan Header"). */
  expandLabel?: string
  collapseLabel?: string
  /** Accessible name of the header region, in the UI language. */
  regionLabel?: string
  /**
   * List report: the filter dialog on phones. SAP shows no filter bar below 600px; with this prop the header content
   * (the filter fields) is shown there in a full-screen dialog instead, opened by a header button with the number of
   * active filters ("Filter (2)"), and the summary line stays visible. From 600px up nothing changes. For a filter
   * bar with live update: the fields apply as they change, as in the bar, so the dialog has one closing button (a
   * bar with a Go button needs SAP's OK and Cancel over draft values: build that dialog yourself). The fields are
   * mounted in the dialog or in the header, never both, and the dialog is outside any <form> around the header:
   * keep the values in state above the header. Texts in the UI language.
   */
  filters?: {
    /** The button's text and the dialog's title ("Filter"). */
    label: string
    /** How many filters have a value, the search field included. 0 shows no number. */
    count: number
    /** The dialog's closing button ("Tutup"): a Transparent button, as it only closes. */
    closeLabel: string
    /** Optional second button that clears every filter ("Hapus Filter"); shown while count is above 0. */
    clearLabel?: string
    onClear?: () => void
    /** Locale for the number, the UI language ("id-ID"). */
    locale?: string
  }
}

export function FioriPageHeader({
  title, subtitle, breadcrumbs, keyInfo, actions, summary, expanded, defaultExpanded = true, onExpandedChange,
  expandLabel = "Expand Header", collapseLabel = "Collapse Header", regionLabel = "Page header", filters, className, children, ...props
}: HeaderProps) {
  const [inner, setInner] = React.useState(defaultExpanded)
  const open = expanded ?? inner
  const setOpen = (v: boolean) => { if (expanded === undefined) setInner(v); onExpandedChange?.(v) }
  const contentId = React.useId()
  const closeRef = React.useRef<HTMLButtonElement>(null)
  const sizeS = useSizeS()
  // On phones the filters live in the dialog: the header has no content to collapse and shows its summary line.
  // toArray drops null and false, so a conditional child that renders nothing is no header content.
  const hasChildren = React.Children.toArray(children).length > 0
  const inDialog = !!filters && sizeS && hasChildren
  const hasContent = hasChildren && !inDialog
  const [filtersOpen, setFiltersOpen] = React.useState(false)
  const contentRef = React.useRef<HTMLDivElement>(null)
  const triggerRef = React.useRef<HTMLButtonElement>(null)
  const wasInDialog = React.useRef(false)
  // Read before the commit that moves the fields: was keyboard focus in the header content?
  const focusWasInContent = typeof document !== "undefined" && !!document.getElementById(contentId)?.contains(document.activeElement)
  React.useEffect(() => {
    // The fields change place when the viewport crosses 600px (a phone is turned, a window is resized). Focus goes
    // with them instead of dropping to <body>: with the dialog open, to the first field in the expanded header; from a
    // field in the header, to the button that now opens the dialog.
    if (wasInDialog.current && !inDialog && filtersOpen) {
      setFiltersOpen(false)
      setOpen(true)
      requestAnimationFrame(() => contentRef.current?.querySelector<HTMLElement>('input, select, textarea, button, [tabindex]:not([tabindex="-1"])')?.focus())
    } else if (!wasInDialog.current && inDialog && focusWasInContent) triggerRef.current?.focus()
    wasInDialog.current = inDialog
  }, [inDialog]) // eslint-disable-line react-hooks/exhaustive-deps
  const filterDialog = inDialog && filters ? (
    <Dialog open={filtersOpen} onOpenChange={setFiltersOpen}>
      <DialogTrigger asChild>
        <Button ref={triggerRef} type="button" variant="outline" data-fiori="filter-button">
          {filters.label}{filters.count > 0 ? ` (${new Intl.NumberFormat(filters.locale).format(filters.count)})` : null}
        </Button>
      </DialogTrigger>
      {/* The title names the dialog, so it needs no description (aria-describedby is switched off, not left dangling).
          fiori-shadcn.css hides shadcn's own X button here: the footer has the closing button. */}
      <DialogContent data-fiori-dialog data-fiori="filter-dialog" aria-describedby={undefined}>
        <DialogHeader><DialogTitle>{filters.label}</DialogTitle></DialogHeader>
        <div data-fiori-dialog-body>{children}</div>
        {/* Actions at the end of one row (the left in RTL), wrapping when they do not fit; the closing button last. */}
        <DialogFooter className="flex-row flex-wrap justify-end">
          {/* The clear button goes away with the last filter, so focus moves to the closing button first. */}
          {filters.clearLabel && filters.onClear && filters.count > 0 ? (
            <Button type="button" variant="ghost" onClick={() => { closeRef.current?.focus(); filters.onClear?.() }}>{filters.clearLabel}</Button>
          ) : null}
          <DialogClose asChild><Button ref={closeRef} type="button" variant="ghost">{filters.closeLabel}</Button></DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  ) : null
  return (
    <section
      data-fiori="page-header"
      data-expanded={hasContent ? open : undefined}
      aria-label={regionLabel}
      className={cn("sticky z-20 border-b border-border bg-card px-4 pt-3 sm:px-8 xl:px-12", hasContent ? "pb-11 pointer-coarse:pb-14" : "pb-3", className)}
      style={{ top: "var(--fiori-shell-h, 0px)" }}
      {...props}
    >
      <div className="flex flex-wrap items-start gap-x-4 gap-y-2">
        <div className="min-w-0 flex-1">
          {breadcrumbs ? <div className="mb-1">{breadcrumbs}</div> : null}
          <h1 className={cn("font-bold break-words text-foreground", inDialog || (hasContent && !open) ? "text-xl" : "text-2xl")}>{title}</h1>
          {subtitle ? <p className="mt-0.5 text-sm text-muted-foreground">{subtitle}</p> : null}
          {summary && (inDialog || (hasContent && !open)) ? <p className="mt-1 text-sm text-muted-foreground">{summary}</p> : null}
        </div>
        {keyInfo ? <div className="flex items-center gap-4 self-center">{keyInfo}</div> : null}
        {actions || filterDialog ? <div className="ms-auto flex flex-wrap items-center justify-end gap-2">{filterDialog}{actions}</div> : null}
      </div>
      {hasContent ? (
        <>
          <div ref={contentRef} id={contentId} hidden={!open} className="pt-3">{children}</div>
          {/* Inside the header's bottom padding: it never covers the toolbar or content below (WCAG 2.5.8). */}
          <div className="pointer-events-none absolute inset-x-0 bottom-1.5 flex justify-center">
            <TooltipProvider>
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    type="button"
                    data-fiori="header-toggle"
                    variant="outline"
                    size="icon-sm"
                    className="pointer-events-auto rounded-full bg-card"
                    aria-expanded={open}
                    aria-controls={contentId}
                    aria-label={open ? collapseLabel : expandLabel}
                    onClick={() => setOpen(!open)}
                  >
                    {open ? <ChevronUp aria-hidden="true" /> : <ChevronDown aria-hidden="true" />}
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{open ? collapseLabel : expandLabel}</TooltipContent>
              </Tooltip>
            </TooltipProvider>
          </div>
        </>
      ) : null}
    </section>
  )
}

export function FioriPageContent({ className, ...props }: React.ComponentProps<"main">) {
  return <main data-fiori="page-content" className={cn("flex flex-1 flex-col gap-4 px-4 py-6 sm:px-8 xl:px-12", className)} {...props} />
}

type BlockProps = Omit<React.ComponentProps<"section">, "title"> & {
  /** Block title (h2). With count, it reads "Title (count)", as Fiori table titles do. */
  title?: React.ReactNode
  /** Number of items; not shown when it is 0. Leave it out in growing mode (items load as the user scrolls). */
  count?: number
  /** Toolbar actions, right-aligned: Transparent (ghost) for items' actions, Create first. They wrap; on phones keep
   *  two or three visible and put the rest in a "More" DropdownMenu (stack-mapping.md §5). */
  actions?: React.ReactNode
  /** Keep the toolbar (title, count, actions) visible while the block scrolls: list reports and long tables. */
  stickyToolbar?: boolean
  headingLevel?: 2 | 3
  /** No padding around the content (tables). */
  flush?: boolean
  /** Locale for the count, the UI language ("id-ID"). */
  locale?: string
}

export function FioriBlock({ title, count, actions, stickyToolbar, headingLevel = 2, flush, locale, className, children, ...props }: BlockProps) {
  const ref = React.useRef<HTMLElement>(null)
  const headingId = React.useId()
  React.useLayoutEffect(() => {
    const block = ref.current
    const bar = block?.querySelector<HTMLElement>(':scope > [data-fiori="block-toolbar"]')
    if (!block || !bar || !stickyToolbar) return
    const ro = new ResizeObserver(() => block.style.setProperty("--fiori-toolbar-h", `${bar.offsetHeight}px`))
    ro.observe(bar)
    return () => ro.disconnect()
  }, [stickyToolbar])
  const Heading = headingLevel === 3 ? "h3" : "h2"
  const hasBar = title != null || actions != null
  return (
    <section
      ref={ref}
      data-fiori="block"
      data-sticky-toolbar={stickyToolbar ? "" : undefined}
      aria-labelledby={title != null ? headingId : undefined}
      className={cn("rounded-xl border border-border bg-card text-card-foreground", className)}
      {...props}
    >
      {hasBar ? (
        <div data-fiori="block-toolbar" className="flex min-h-12 flex-wrap items-center gap-2 rounded-t-xl border-b border-border bg-card px-4 py-2">
          {title != null ? (
            <Heading id={headingId} className="me-auto text-base font-bold">
              {title}{count != null && count > 0 ? ` (${new Intl.NumberFormat(locale).format(count)})` : null}
            </Heading>
          ) : <span className="me-auto" />}
          {actions ? <div className="flex flex-wrap items-center justify-end gap-1">{actions}</div> : null}
        </div>
      ) : null}
      <div className={cn(flush ? "" : "p-4")}>{children}</div>
    </section>
  )
}

type FooterProps = React.ComponentProps<"footer"> & {
  /** Left side: the message button (FioriMessageButton) when the form has messages. */
  start?: React.ReactNode
  /** Accessible name of the footer, in the UI language. */
  label?: string
}

/** Sticky footer toolbar for edit and create: finalizing actions right-aligned, Cancel last. */
export function FioriPageFooter({ start, label, className, children, ...props }: FooterProps) {
  return (
    <footer
      data-fiori="page-footer"
      className={cn(
        "sticky bottom-0 z-20 flex items-center gap-2 border-t border-border bg-card py-2",
        "pr-[max(1rem,env(safe-area-inset-right))] pl-[max(1rem,env(safe-area-inset-left))] pb-[max(0.5rem,env(safe-area-inset-bottom))]",
        "sm:pr-[max(2rem,env(safe-area-inset-right))] sm:pl-[max(2rem,env(safe-area-inset-left))]",
        className
      )}
      aria-label={label}
      {...props}
    >
      <div className="me-auto flex items-center">{start}</div>
      <div className="flex flex-wrap items-center justify-end gap-2">{children}</div>
    </footer>
  )
}
