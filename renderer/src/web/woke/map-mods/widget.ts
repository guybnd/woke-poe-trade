import { shallowRef } from 'vue'
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { AppConfig } from '@/web/Config'
import type { MapCheckConfig } from '@/web/map-check/common'
import { importAptMapRatings, moveHeistRatings } from './apt-import'
import { heistRowOf } from './data'
import { DEFAULT_JUICE_WEIGHTS, carryRewordedRatings, defaultProfile } from './rules'
import type { JuiceWeights, MapModProfile } from './rules'
import type { FarmGoal } from './goal-chips'
import type { FarmTemplate } from './farm-templates'
import type { Poe2MapModsState } from './poe2/state'

export const MAP_MODS_TYPE = 'woke-map-mods'
// copy-item target for the checker's own hotkey.
export const MAP_MODS_TARGET = 'woke-map-mods'

// Bumped by "Edit rewards" on the map check card: the Map mods window opens on
// the Maps tab and points at its Rewards table.
export const rewardsAsk = shallowRef(0)
export function showRewards () { rewardsAsk.value++ }

export interface MapModsWidget extends Widget {
  anchor: Anchor
  hotkey: string | null
  // Pastes the active profile's regex into the stash search.
  regexHotkey: string | null
  // Last generated regex, kept here so the hotkey can paste it.
  regexText: string
  // Show the slim verdict strip on APT's price check and item info windows.
  stripOnPriceCheck: boolean
  activeProfile: number
  profiles: MapModProfile[]
  // Valdo map mods met so far (valdo/skips.ts), as "Add a mod" suggestions.
  valdoSeen?: string[]
  weights: JuiceWeights
  // APT's map check ratings were brought over.
  aptImported?: boolean
  // ...again when its list and card were removed, for marks made after that.
  aptImportedFinal?: boolean
  // Map scan (merged in from its own window): reads hovered map tooltips with
  // OCR. Turns scan mode on and off.
  scanHotkey: string | null
  // Rolling mode: lock onto the hovered map's tooltip and re-read only that.
  scanRollHotkey: string | null
  // Flash the badge when a reroll on the same map turns it into a "run".
  scanAlertOnPass: boolean
  // What you farm (goal.ts): which map numbers start on in price checks, and
  // the Planner's goal. Unset: any.
  goal?: FarmGoal
  // Your own Farming buttons (farm-templates.ts), and the one in use.
  farmTemplates?: FarmTemplate[]
  farmTemplate?: string
  // PoE 2's waystone and tablet ratings, search and minimums (poe2/state.ts).
  // PoE 1 never reads it.
  poe2?: Poe2MapModsState
}

// The stash search the paste hotkey types, for the game being played. PoE 1's
// map regex and PoE 2's waystone/tablet search are kept apart: one shared text
// pasted the other game's search after a game switch until the window was opened.
export function mapModsPasteText (w: Pick<MapModsWidget, 'regexText' | 'poe2'>, poe2: boolean): string {
  if (!poe2) return w.regexText
  const s = w.poe2
  if (!s?.regexText || typeof s.regexText !== 'object') return ''
  const kind = s.kind === 'tablet' ? 'tablet' : 'waystone'
  return typeof s.regexText[kind] === 'string' ? s.regexText[kind] : ''
}

export function initMapModsWidget (w: MapModsWidget) {
  w.wmTitle = 'Map mods'
  w.wmFlags = ['invisible-on-blur']
  w.anchor = { pos: 'tc', x: 50, y: 10 }
  w.hotkey = 'Alt + M'
  w.regexHotkey = null
  w.regexText = ''
  w.stripOnPriceCheck = true
  w.activeProfile = 1
  w.profiles = [defaultProfile()]
  w.weights = { ...DEFAULT_JUICE_WEIGHTS }
  // Kept when set already: Map scan's keys carried over (Config.ts), or null
  // because Map scan was switched off. Otherwise the defaults, when no other
  // window has them: only the first Map mods window scans, and a key another
  // tool uses isn't taken over.
  const taken = takenKeys(w)
  if (w.scanHotkey === undefined) w.scanHotkey = taken.has('Alt + S') ? null : 'Alt + S'
  if (w.scanRollHotkey === undefined) w.scanRollHotkey = taken.has('Alt + R') ? null : 'Alt + R'
  if (typeof w.scanAlertOnPass !== 'boolean') w.scanAlertOnPass = true
  importAptOnce(w)
}

// Hotkeys the rest of the config uses ("Alt + S"), and every key of another
// Map mods window (only the first one scans). Empty when the config isn't loaded.
function takenKeys (w: MapModsWidget): Set<string> {
  try {
    const others = AppConfig().widgets.filter(_ => _.wmId !== w.wmId)
    if (others.some(_ => _.wmType === MAP_MODS_TYPE)) return new Set(['Alt + S', 'Alt + R'])
    return new Set([...JSON.stringify(others).matchAll(/"((?:[A-Z][a-z]+ \+ )+\w+)"/g)].map(m => m[1]))
  } catch { return new Set() }
}

// APT's item info map check is replaced by this module: bring its ratings over.
// A config that already imported them only takes heist marks, since APT's heist
// card stayed in use after that. Its map marks stay as they are: a mod missing
// here may be one the player un-rated, and deleted profiles stay deleted.
export function importAptOnce (w: MapModsWidget) {
  if (w.aptImportedFinal) return
  const firstImport = !w.aptImported
  w.aptImported = true
  w.aptImportedFinal = true
  try {
    const itemCheck = AppConfig().widgets.find(_ => _.wmType === 'item-check') as { maps?: MapCheckConfig } | undefined
    moveHeistRatings(w.profiles, heistRowOf)
    const maps = itemCheck?.maps
    if (firstImport || !maps) importAptMapRatings(w.profiles, maps, heistRowOf)
    else importAptMapRatings(w.profiles, { ...maps, selectedStats: maps.selectedStats.filter(s => heistRowOf(s.matcher)) }, heistRowOf, false)
    for (const p of w.profiles) carryRewordedRatings(p.ratings)
  } catch {}
}

// Fills fields missing from configs saved by older versions.
export function normalizeMapModsWidget (w: MapModsWidget) {
  if (!w.anchor) w.anchor = { pos: 'tc', x: 50, y: 10 }
  if (!Array.isArray(w.profiles) || !w.profiles.length) w.profiles = [defaultProfile()]
  if (!w.profiles.some(p => p.id === w.activeProfile)) w.activeProfile = w.profiles[0].id
  // Only write when a weight is missing. The settings page normalizes on every
  // render, and a fresh object each time re-triggered it forever (froze the app).
  const weights = w.weights as Partial<JuiceWeights> | undefined
  if (!weights || (Object.keys(DEFAULT_JUICE_WEIGHTS) as Array<keyof JuiceWeights>).some(k => typeof weights[k] !== 'number')) {
    w.weights = { ...DEFAULT_JUICE_WEIGHTS, ...(weights ?? {}) }
  }
  if (typeof w.stripOnPriceCheck !== 'boolean') w.stripOnPriceCheck = true
  if (w.hotkey === undefined) w.hotkey = null
  if (w.regexHotkey === undefined) w.regexHotkey = null
  if (typeof w.regexText !== 'string') w.regexText = ''
  // Before the split, PoE 2's window wrote its search here: PoE 1 would paste it.
  const p2 = w.poe2?.regexText
  if (w.regexText && p2 && typeof p2 === 'object' && (w.regexText === p2.waystone || w.regexText === p2.tablet)) w.regexText = ''
  // A Map mods window from before the merge never had scan keys.
  if (w.scanHotkey === undefined) w.scanHotkey = null
  if (w.scanRollHotkey === undefined) w.scanRollHotkey = null
  if (typeof w.scanAlertOnPass !== 'boolean') w.scanAlertOnPass = true
  for (const p of w.profiles) {
    if (!p.mins || typeof p.mins !== 'object') p.mins = {}
    if (p.highlight !== 'bad') p.highlight = 'good'
    if (!p.ratings || typeof p.ratings !== 'object') p.ratings = {}
    if (!p.heistRatings || typeof p.heistRatings !== 'object') p.heistRatings = {}
    if (!p.chartRatings || typeof p.chartRatings !== 'object') p.chartRatings = {}
    // Valdo skips (valdo/skips.ts): lists of text, or nothing.
    if (p.valdoSkip !== undefined && !Array.isArray(p.valdoSkip)) p.valdoSkip = undefined
    if (p.valdoKeep !== undefined && !Array.isArray(p.valdoKeep)) p.valdoKeep = undefined
  }
  if (w.valdoSeen !== undefined && !Array.isArray(w.valdoSeen)) w.valdoSeen = undefined
  if (w.farmTemplates !== undefined && !Array.isArray(w.farmTemplates)) w.farmTemplates = undefined
  else if (w.farmTemplates) {
    w.farmTemplates = w.farmTemplates.filter(t => t && typeof t.id === 'string' && typeof t.name === 'string' && Array.isArray(t.on))
  }
  importAptOnce(w)
}

export function activeProfile (w: MapModsWidget): MapModProfile {
  return w.profiles.find(p => p.id === w.activeProfile) ?? w.profiles[0]
}
