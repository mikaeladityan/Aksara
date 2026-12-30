/*
 * fiori-messages.tsx: the Fiori message button and message popover for React + shadcn/ui (sap-fiori skill kit).
 * The footer's left side shows the most critical message type and how many messages have that type; pressing it
 * opens a popover that lists all messages, grouped, each with its type for screen readers and linked to its field.
 * The popover never grows past the screen (WCAG 1.4.4, 1.4.10): its height is bounded by the space the popover
 * primitive reports, and its list scrolls. For pages with a footer toolbar (object page, create and edit pages);
 * a small dialog or a partial-edit area shows value states on its fields instead (stack-mapping.md §7).
 * Needs the project's shadcn Popover, Tooltip and Button, fiori-shadcn.css, and lucide-react. Texts are props.
 *
 *   const [open, setOpen] = useState(false)
 *   // On Save with errors: validate everything, then setOpen(true). It never opens by itself while typing.
 *   <FioriPageFooter start={<FioriMessageButton messages={messages} open={open} onOpenChange={setOpen}
 *       title="Pesan" buttonLabel={(n, type, total) => `${n} kesalahan, ${total} pesan`}
 *       typeLabels={{ error: "Kesalahan", warning: "Peringatan", success: "Berhasil", information: "Informasi" }}
 *       onNavigate={(m) => { if (m.fieldId === "ref") setHeaderExpanded(true) }} />}>…</FioriPageFooter>
 *
 * Pressing a message moves focus to its field. A field that cannot take focus at that moment (in collapsed header
 * content, a hidden tab, a collapsed section) leaves focus on the message button; reveal it in onNavigate, which runs
 * before the popover closes, so the focus move succeeds.
 */
import * as React from "react"
import { CircleAlert, CircleCheck, CircleX, Info } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip"
import { cn } from "@/lib/utils"

export type FioriMessageType = "error" | "warning" | "success" | "information"

export type FioriMessage = {
  id: string
  type: FioriMessageType
  /** What happened and how to fix it, in the UI language ("Jumlah wajib diisi."). */
  title: string
  /** Where: the field label or the item ("Jumlah", "Baris 3"). */
  subtitle?: string
  /** id of the field the message belongs to: pressing the message moves focus there. */
  fieldId?: string
  /** Group heading, for example the form section or "Last Action: Save" in the UI language. */
  group?: string
}

const ORDER: FioriMessageType[] = ["error", "warning", "success", "information"]
const ICON = { error: CircleX, warning: CircleAlert, success: CircleCheck, information: Info }
const COLOR = { error: "text-negative", warning: "text-critical", success: "text-positive", information: "text-information" }

const TYPE_LABELS: Record<FioriMessageType, string> = { error: "Error", warning: "Warning", success: "Success", information: "Information" }

type Props = {
  messages: FioriMessage[]
  open: boolean
  onOpenChange: (open: boolean) => void
  /** Popover heading in the UI language ("Pesan"); the total count follows it. */
  title: string
  /**
   * Accessible name and tooltip of the button, in the UI language. count = the messages of the most critical type
   * (the number the button shows, as in Fiori), total = all messages: (2, "error", 5) => "2 kesalahan, 5 pesan".
   */
  buttonLabel: (count: number, type: FioriMessageType, total: number) => string
  /** Each message's type as screen readers hear it before the text, in the UI language. English by default. */
  typeLabels?: Partial<Record<FioriMessageType, string>>
  /** Called when a message is pressed, before the popover closes: reveal its field (expand the header, switch the tab). */
  onNavigate?: (message: FioriMessage) => void
  className?: string
}

export function FioriMessageButton({ messages, open, onOpenChange, title, buttonLabel, typeLabels, onNavigate, className }: Props) {
  const target = React.useRef<string | null>(null)
  const headingId = React.useId()
  if (messages.length === 0) return null
  const top = ORDER.find((t) => messages.some((m) => m.type === t)) ?? "information"
  const count = messages.filter((m) => m.type === top).length
  const label = buttonLabel(count, top, messages.length)
  const typeLabel = (t: FioriMessageType) => typeLabels?.[t] ?? TYPE_LABELS[t]
  const Icon = ICON[top]
  const groups = new Map<string, FioriMessage[]>()
  for (const m of [...messages].sort((a, b) => ORDER.indexOf(a.type) - ORDER.indexOf(b.type))) {
    const key = m.group ?? ""
    groups.set(key, [...(groups.get(key) ?? []), m])
  }
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <TooltipProvider>
        <Tooltip>
          <TooltipTrigger asChild>
            <PopoverTrigger asChild>
              <Button
                type="button"
                variant="ghost"
                data-button="transparent"
                data-fiori="message-button"
                data-severity={top}
                aria-label={label}
                className={cn(COLOR[top], className)}
              >
                <Icon aria-hidden="true" />
                <span aria-hidden="true">{count}</span>
              </Button>
            </PopoverTrigger>
          </TooltipTrigger>
          <TooltipContent>{label}</TooltipContent>
        </Tooltip>
      </TooltipProvider>
      <PopoverContent
        side="top"
        align="start"
        collisionPadding={16}
        aria-labelledby={headingId}
        className="flex w-[min(24rem,calc(100vw-2rem-env(safe-area-inset-left)-env(safe-area-inset-right)))] flex-col gap-0 p-0"
        style={{ maxHeight: "min(28rem, var(--radix-popover-content-available-height, 70dvh), var(--available-height, 70dvh))" }}
        onCloseAutoFocus={(e) => {
          const id = target.current
          target.current = null
          const el = id ? document.getElementById(id) : null
          if (!el) return
          el.focus()
          // Only when the field took focus; otherwise Radix returns focus to the message button, never to <body>.
          if (document.activeElement === el) { e.preventDefault(); el.scrollIntoView({ block: "nearest" }) }
        }}
      >
        <h2 id={headingId} className="shrink-0 border-b border-border px-4 py-3 text-base font-bold">{title} ({messages.length})</h2>
        <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain">
          {[...groups].map(([group, items]) => (
            <section key={group || "_"} aria-label={group || undefined}>
              {group ? <h3 className="bg-muted px-4 py-1.5 text-sm font-bold">{group}</h3> : null}
              <ul>
                {items.map((m) => {
                  const MIcon = ICON[m.type]
                  const body = (
                    <>
                      <MIcon className={cn("mt-0.5 size-4 shrink-0", COLOR[m.type])} aria-hidden="true" />
                      <span className="min-w-0 text-start">
                        <span className="block text-sm break-words"><span className="sr-only">{typeLabel(m.type)}: </span>{m.title}</span>
                        {m.subtitle ? <span className="block text-xs text-muted-foreground">{m.subtitle}</span> : null}
                      </span>
                    </>
                  )
                  return (
                    <li key={m.id} className="border-b border-border last:border-b-0">
                      {m.fieldId ? (
                        <button
                          type="button"
                          data-fiori="message-item"
                          className="flex min-h-8 w-full items-start gap-2 px-4 py-2 hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring pointer-coarse:min-h-11"
                          onClick={() => { target.current = m.fieldId ?? null; onNavigate?.(m); onOpenChange(false) }}
                        >
                          {body}
                        </button>
                      ) : (
                        <div className="flex items-start gap-2 px-4 py-2">{body}</div>
                      )}
                    </li>
                  )
                })}
              </ul>
            </section>
          ))}
        </div>
      </PopoverContent>
    </Popover>
  )
}
