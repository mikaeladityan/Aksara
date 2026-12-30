/*
 * fiori-object.tsx: Fiori object display for React + shadcn/ui + Tailwind CSS 4 (sap-fiori skill kit).
 * Object status (semantic text + icon, never color alone), object number (amounts and quantities, tabular,
 * unit quieter), object identifier (bold name + secondary ID). Needs fiori-shadcn.css for the text-positive,
 * text-critical, text-negative and text-information colors. Copy into the project and adjust the "@/" import.
 */
import * as React from "react"
import { CircleAlert, CircleCheck, CircleX, Info } from "lucide-react"

import { cn } from "@/lib/utils"

export type FioriState = "positive" | "critical" | "negative" | "information" | "none"

const TEXT: Record<FioriState, string> = {
  positive: "text-positive",
  critical: "text-critical",
  negative: "text-negative",
  information: "text-information",
  none: "text-foreground",
}
const ICON: Record<Exclude<FioriState, "none">, typeof CircleCheck> = {
  positive: CircleCheck,
  critical: CircleAlert,
  negative: CircleX,
  information: Info,
}

type StatusProps = React.ComponentProps<"span"> & {
  state?: FioriState
  /** Show the state icon before the text (default true). The text always carries the meaning. */
  icon?: boolean
}

/**
 * Object status: descriptive text in the semantic text color, with an icon. Not a filled pill: Fiori's inverted
 * (filled) status is for one crucial status per item, rarely, and this component does not draw it.
 */
export function ObjectStatus({ state = "none", icon = true, className, children, ...props }: StatusProps) {
  const Icon = state === "none" ? null : ICON[state]
  return (
    <span data-fiori="object-status" data-state={state} className={cn("inline-flex items-center gap-1 text-sm", TEXT[state], className)} {...props}>
      {Icon && icon ? <Icon className="size-4 shrink-0" aria-hidden="true" /> : null}
      <span>{children}</span>
    </span>
  )
}

type NumberProps = React.ComponentProps<"span"> & {
  /** The value already formatted in the UI locale (Intl.NumberFormat), never a raw number string. */
  value: React.ReactNode
  /** Unit or ISO currency code, shown quieter after the value. */
  unit?: React.ReactNode
  state?: FioriState
  /** The key amount of a row: bold. One emphasized object number per row. */
  emphasized?: boolean
  /** Header facets only: large object number, never bold (Fiori: a large object number is not emphasized). */
  large?: boolean
}

/** Object number: right-align its table cell (className="text-right") as Fiori does for amounts and quantities. */
export function ObjectNumber({ value, unit, state = "none", emphasized = true, large, className, ...props }: NumberProps) {
  return (
    <span
      data-fiori="object-number"
      className={cn("inline-flex items-baseline gap-1 whitespace-nowrap tabular-nums", TEXT[state], large ? "text-2xl" : "text-sm", className)}
      {...props}
    >
      <span className={emphasized && !large ? "font-bold" : undefined}>{value}</span>
      {unit ? <span className={cn("text-xs", state === "none" ? "text-muted-foreground" : undefined)}>{unit}</span> : null}
    </span>
  )
}

type IdentifierProps = Omit<React.ComponentProps<"span">, "title"> & {
  /** The object's name: bold; a link (pass an <a> or router Link) when it navigates. */
  title: React.ReactNode
  /** The ID or a short description, secondary. */
  text?: React.ReactNode
}

export function ObjectIdentifier({ title, text, className, ...props }: IdentifierProps) {
  return (
    <span data-fiori="object-identifier" className={cn("inline-flex min-w-0 flex-col gap-0.5", className)} {...props}>
      <span className="font-bold break-words text-foreground">{title}</span>
      {text ? <span className="text-sm text-muted-foreground">{text}</span> : null}
    </span>
  )
}
