// Shared state for the item being price checked right now. The roll buttons
// and mod worth tags sit above the filters, the verdict and drivers below
// them, so they meet here instead of passing props through APT's components.

import { shallowRef } from 'vue'
import type { ParsedItem } from '@/parser'
import type { ModWorth } from './mod-worth'

/** Measured drivers for the checked item, from "What drives the price". */
export const measuredDrivers = shallowRef<{ item: ParsedItem, list: Array<{ statRef: string, share: number | null }> } | null>(null)
/** The verdict's headline price for the checked item, in chaos. */
export const checkedFair = shallowRef<{ item: ParsedItem, chaos: number } | null>(null)
/** Worth per mod (by statRef) for the checked item. */
export const modWorth = shallowRef<{ item: ParsedItem, map: Map<string, ModWorth> } | null>(null)
