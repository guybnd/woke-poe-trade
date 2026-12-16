// woke: the settings that decide a new price check's ticks, read without
// importing the app's settings (Config pulls the window in, and filters are
// built in tests and workers that have none). price-insight/tick-prefs.ts
// plugs the real settings in; until then: the wanted list, no overrides.
import type { ParsedItem } from '@/parser'
import type { StatFilter } from './interfaces'

export type RareAutoTick = 'wanted' | 'off'

export interface TickSettings {
  // A rare starts with its gear's wanted mods ticked, or nothing.
  rareAutoTick: RareAutoTick
  // The right-click menu's Always / Never tick, by tickKey.
  prefs: Record<string, 'on' | 'off'>
}

// The row's kind and stat: a ring's life total and an explicit life line are
// different rows.
export const tickKey = (f: StatFilter) => `${f.tag}|${f.statRef}`

let read: () => TickSettings = () => ({ rareAutoTick: 'wanted', prefs: {} })

export function useTickSettings (fn: () => TickSettings) { read = fn }

type Source = StatFilter['sources'][number]

// The wanted mods list's picks (wanted-mods.ts), plugged in when its chunk
// loads after startup: kept out of startup JS, which has a strict budget.
// Until then a rare ticks by tier alone, as before.
export interface RarePicker {
  // A mod its gear's list says nobody searches for.
  isNever (item: ParsedItem, source: Source): boolean
  // The rows to tick, best first; undefined when the gear has no list.
  rank (open: StatFilter[], item: ParsedItem, isTop: (f: StatFilter, s: Source, maxTier: number) => boolean): StatFilter[] | undefined
}
let picker: RarePicker | null = null
export function useRarePicker (p: RarePicker | null) { picker = p }
export const rarePicker = () => picker

export function tickSettings (): TickSettings {
  try {
    return read()
  } catch {
    // Settings not loaded yet (first start).
    return { rareAutoTick: 'wanted', prefs: {} }
  }
}
