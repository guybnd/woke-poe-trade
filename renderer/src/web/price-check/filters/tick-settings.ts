// woke: the settings that decide a new price check's ticks, read without
// importing the app's settings (Config pulls the window in, and filters are
// built in tests and workers that have none). price-insight/tick-prefs.ts
// plugs the real settings in; until then: the wanted list, no overrides.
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

export function tickSettings (): TickSettings {
  try {
    return read()
  } catch {
    // Settings not loaded yet (first start).
    return { rareAutoTick: 'wanted', prefs: {} }
  }
}
