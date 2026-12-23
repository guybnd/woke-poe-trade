import type { Settings } from './timeline'
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { isPatch, isValidEdit } from './edits'
import type { FilterEdit } from './edits'
import { DEFAULT_BUILD_RULES } from './build-rules'
import type { BuildRuleSwitches } from './build-rules'
import { DEFAULT_SAFETY_NET } from './safety'
import type { SafetyNet } from './safety'
import { clampLevel, defaultStrictnessAuto, ladderForGame } from './strictness'
import { isPoe2Loot } from './loot-game'
import type { StrictnessAuto } from './strictness'
import type { OwnRule } from './rules'
import { defaultPresets, normalizePresets } from './presets'
import type { Presets } from './presets'
import { migrateLootPresets } from './loot-presets'
import type { NormalizeOpts } from './weight-settings'
import { popupAnchor } from '../ui/window-anchor'
import { sortKeys } from './hotkey-match'

export const LOOT_FILTER_TYPE = 'woke-loot-filter'
// copy-item target: sample the hovered item and open its rule card.
export const LOOT_FILTER_SAMPLE_TARGET = 'woke-loot-filter'

export type SaveMode = 'copy' | 'overwrite'

// Price moves from when the editor could also open other filter files. They do
// nothing now; only the last save's signature still counts them (store.ts
// adoptOldSave drops them).
interface OldPriceTiers {
  on: boolean
  moves: Array<{ type: string, base: string, from: string, to: string, league?: string }>
}

// Your filter as a save wrote it: all a share code holds. Points kept by
// older versions have only `edits`.
export interface SavePoint {
  ts: number
  label: string
  edits: FilterEdit[]
  rules?: OwnRule[]
  presets?: Presets
}

export const HISTORY_SIZE = 20
// All of them together, as JSON: the oldest go first.
export const HISTORY_MAX_CHARS = 500_000

export interface NeverSinkSource {
  // This filter once came from GitHub: it still saves to the file it had then.
  on: boolean
  // Strictness in use, 0 (Soft) to 6 (Uber plus).
  level: number
}

export function defaultNeverSink (): NeverSinkSource {
  return { on: false, level: 1 }
}

export const NEVERSINK_OUTPUT = 'NeverSink (woke).filter'
// What our own filter saves to when no filter file was ever picked.
export const OWN_OUTPUT = 'Loot filter (woke).filter'

// A named whole filter (profiles.ts). The one in use keeps its settings on the
// widget; the others carry them in `data`.
export interface FilterProfile {
  id: number
  name: string
  // Saves to the file it had before profiles ("NeverSink (woke).filter" and
  // the like) until it's renamed; then, like every other, "<name> (woke).filter".
  legacyFile?: boolean
  // The settings of a profile not in use; the one in use has none here.
  data?: Partial<LootFilterWidget>
}

export const PROFILE_NAME_MAX = 40

export function cleanProfileName (name: string): string {
  return name.replace(/[<>:"/\\|?*]+/g, ' ').replace(/\s+/g, ' ').trim().slice(0, PROFILE_NAME_MAX)
}

export interface LootFilterWidget extends Widget {
  anchor: Anchor
  // Where you last dragged the Alt+F card; unset, it opens beside the stash
  // or inventory (WidgetLootFilter cardAnchor).
  cardAnchor?: Anchor
  // Hover an item and press: card with the rule that matched it.
  sampleHotkey: string | null
  // Opens the full editor.
  editorHotkey: string | null
  // Types /itemfilter in chat. One press, one command.
  reloadHotkey: string | null
  // Empty: Documents/My Games/Path of Exile.
  folder: string
  // The filter file this one was started from, when the editor could still open
  // other files. Now they only name the file it saves to (outputName), so that
  // file stays the one you picked in game: "<source> (woke).filter", or the
  // source itself with 'overwrite'.
  sourceName: string
  sourceOnline: boolean
  sourceTitle: string
  saveMode: SaveMode
  // After saving, type `/itemfilter <name>` in chat to make the game reload it.
  reloadViaChat: boolean
  // Outside town or your hideout, that command waits for you to press Reload now.
  reloadWhenSafe: boolean
  edits: FilterEdit[]
  // Area level used for AreaLevel conditions when Client.txt hasn't shown one.
  fallbackAreaLevel: number
  // Rules made from the active PoB build (top of the saved filter).
  buildRules: BuildRuleSwitches
  // Fingerprint of the build rules at the last save, to flag unsaved changes.
  savedBuildSig?: string
  // Fingerprint of the rules, presets and safety net at the last save.
  savedExtraSig?: string
  // The Loot tab's rules at the last save (store.ts lootSig).
  savedLootSig?: string
  // The app's shipped defaults at the last save (defaults-stamp.ts).
  savedDefaultsSig?: string
  // The same without the net's list: your changes, as last saved.
  savedUserSig?: string
  // The poe.ninja snapshot the saved file was built from: its time and league
  // (the startup "prices are days old" check, noapp.ts).
  savedPricesAt?: number
  savedPricesLeague?: string
  // The last no-app copy written (noapp.ts), to know it when the game uses it.
  noApp?: { name: string, at: number, level: number, league: string | null }
  // Your settings as the last save wrote them, for Discard (Guy's F1,
  // 2026-11-29), and the newest undo step they held.
  savedSettings?: Settings
  savedStepTs?: number
  // The strictness the last save wrote. The editor's slider moves the level
  // without saving (Guy 2026-11-30), so this differing reads as unsaved.
  savedLevel?: number
  priceTiers?: OldPriceTiers
  safetyNet: SafetyNet
  // Older versions kept the save points (`history`) and undo steps
  // (`timeline`) here; they now live in their own file (history-file.ts),
  // and these are moved there on first start.
  history?: unknown
  neversink: NeverSinkSource
  // Set up: our own filter (own-base.ts) with woke's rules on it. Off only
  // until the filter is first used, so an overlay nobody set up stays quiet.
  ownBase?: boolean
  // Just moved here from another filter (landOnOwnFilter): the next load saves
  // once, so the game's file matches what the editor shows.
  ownBaseSavePending?: boolean
  strictAuto: StrictnessAuto
  // Rules from the rule builder, on top of NeverSink's.
  rules: OwnRule[]
  presets: Presets
  // "Not for me" on a hidden item, from when the editor had that button: its
  // price then, by group|base. The net leaves it hidden.
  netDismissed: Record<string, number>
  timeline?: unknown
  // Dock icon notices you've turned off, and what each said when you pressed Got it.
  noticesOff: string[]
  noticesSeen: Record<string, string | number>
  // One step stricter / looser.
  stricterHotkey: string | null
  looserHotkey: string | null
  // Named filters you switch between, and the one in use.
  profiles: FilterProfile[]
  activeProfile: number
  // The highest id ever given: a deleted profile's id (and its undo file) is never reused.
  lastProfileId?: number
  // A game's first start (game-fields.ts): turn the Loot tab on once.
  lootFresh?: boolean
}

// Not Alt + Shift + F: that's the editor's (Guy, 2026-12-23).
const RELOAD_KEY = 'Ctrl + Alt + F'

export function initLootFilterWidget (w: LootFilterWidget) {
  w.wmTitle = 'Loot filter'
  w.wmFlags = ['invisible-on-blur']
  w.anchor = popupAnchor()
  w.sampleHotkey = 'Alt + F'
  w.editorHotkey = 'Alt + Shift + F'
  w.reloadHotkey = RELOAD_KEY
  w.folder = ''
  w.sourceName = ''
  w.sourceOnline = false
  w.sourceTitle = ''
  w.saveMode = 'copy'
  w.reloadViaChat = true
  w.reloadWhenSafe = true
  w.edits = []
  w.fallbackAreaLevel = 83
  w.buildRules = { ...DEFAULT_BUILD_RULES }
  w.safetyNet = { ...DEFAULT_SAFETY_NET }
  w.neversink = defaultNeverSink()
  w.strictAuto = defaultStrictnessAuto()
  w.rules = []
  w.presets = defaultPresets()
  w.netDismissed = {}
  w.noticesOff = []
  w.noticesSeen = {}
  w.stricterHotkey = 'Alt + BracketRight'
  w.looserHotkey = 'Alt + BracketLeft'
  w.profiles = []
  w.activeProfile = 1
}

// The editor's hotkeys only register once the widget exists, so it is on every
// overlay from the start. Already set up and hidden: adding it shows nothing.
// `taken` lists keys already in use; two actions on one key would both die.
export function seedLootFilterWidget (wmId: number, taken: string[] = []): LootFilterWidget {
  const w = { wmId, wmType: LOOT_FILTER_TYPE, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
  initLootFilterWidget(w)
  // A new filter starts with the Loot and Equipment tabs on. It goes onto our
  // own base the first time it loads (store.ts load()), not before: an
  // overlay nobody set up stays quiet.
  w.presets.currency.on = true
  w.presets.weights.on = true
  // Order doesn't matter: 'Shift + Alt + F' is 'Alt + Shift + F'.
  const used = new Set(taken.map(sortKeys))
  const free = (key: string | null) => key && !used.has(sortKeys(key)) ? key : null
  w.sampleHotkey = free(w.sampleHotkey)
  w.editorHotkey = free(w.editorHotkey)
  w.reloadHotkey = free(w.reloadHotkey)
  w.stricterHotkey = free(w.stricterHotkey)
  w.looserHotkey = free(w.looserHotkey)
  return w
}

// Strictness levels, their hotkeys and the ladder work once the filter is set
// up (one that once came from GitHub moves onto ours when it loads).
export const levelsOn = (w: { neversink?: { on?: boolean }, ownBase?: boolean }): boolean => w.ownBase === true || w.neversink?.on === true

// Once per config (Config.ts, woke.lootOnByDefault): the Loot and Equipment tabs go on for
// the profile in use and every stored one, as NeverSink's tab is retired.
export function lootOnForAll (w: { presets?: unknown, profiles?: Array<{ data?: { presets?: unknown } }> }) {
  const on = (holder: { presets?: unknown }) => {
    const p = (holder.presets && typeof holder.presets === 'object' ? holder.presets : {}) as Record<string, unknown>
    // Loot and Equipment both (Guy, 2026-11-28: Equipment out of beta too).
    for (const k of ['currency', 'weights']) {
      const c = (p[k] && typeof p[k] === 'object' ? p[k] : {}) as { on?: boolean }
      c.on = true
      p[k] = c
    }
    holder.presets = p
  }
  on(w)
  for (const p of Array.isArray(w.profiles) ? w.profiles : []) if (p?.data && typeof p.data === 'object') on(p.data)
}

export function normalizeLootFilterWidget (w: LootFilterWidget, opts: NormalizeOpts = {}) {
  if (!w.anchor) w.anchor = popupAnchor()
  if (w.sampleHotkey === undefined) w.sampleHotkey = null
  if (w.editorHotkey === undefined) w.editorHotkey = null
  if (w.reloadHotkey === undefined) w.reloadHotkey = RELOAD_KEY
  if (typeof w.folder !== 'string') w.folder = ''
  if (typeof w.sourceName !== 'string') w.sourceName = ''
  if (w.saveMode !== 'overwrite') w.saveMode = 'copy'
  if (typeof w.reloadViaChat !== 'boolean') w.reloadViaChat = true
  if (typeof w.reloadWhenSafe !== 'boolean') w.reloadWhenSafe = true
  if (typeof w.sourceOnline !== 'boolean') w.sourceOnline = false
  if (typeof w.sourceTitle !== 'string') w.sourceTitle = ''
  w.edits = Array.isArray(w.edits) ? w.edits.filter(isValidEdit) : []
  if (typeof w.fallbackAreaLevel !== 'number') w.fallbackAreaLevel = 83
  if (!w.buildRules || typeof w.buildRules !== 'object') w.buildRules = { ...DEFAULT_BUILD_RULES }
  for (const k of Object.keys(DEFAULT_BUILD_RULES) as Array<keyof BuildRuleSwitches>) {
    if (typeof w.buildRules[k] !== 'boolean') w.buildRules[k] = DEFAULT_BUILD_RULES[k]
  }
  keepOldPriceTiers(w)
  if (!w.safetyNet || typeof w.safetyNet !== 'object') w.safetyNet = { ...DEFAULT_SAFETY_NET }
  if (typeof w.safetyNet.on !== 'boolean') w.safetyNet.on = DEFAULT_SAFETY_NET.on
  if (typeof w.safetyNet.minChaos !== 'number' || !(w.safetyNet.minChaos > 0)) w.safetyNet.minChaos = DEFAULT_SAFETY_NET.minChaos
  const last = w.safetyNet.last
  if (last && (!Array.isArray(last.plain) || !Array.isArray(last.unique))) delete w.safetyNet.last
  const ns = w.neversink as Partial<NeverSinkSource> | undefined
  const dn = defaultNeverSink()
  w.neversink = {
    on: typeof ns?.on === 'boolean' ? ns.on : dn.on,
    level: typeof ns?.level === 'number' ? clampLevel(ns.level) : dn.level
  }
  const sa = w.strictAuto as Partial<StrictnessAuto> | undefined
  // Whose fields these are: the game the top level was swapped to (game-fields.ts).
  const poe2 = (w as { fieldsGame?: string }).fieldsGame ? (w as { fieldsGame?: string }).fieldsGame === 'poe2' : isPoe2Loot()
  const da = defaultStrictnessAuto(poe2)
  w.strictAuto = {
    on: typeof sa?.on === 'boolean' ? sa.on : da.on,
    paused: typeof sa?.paused === 'boolean' ? sa.paused : false,
    ladder: Array.isArray(sa?.ladder) && sa!.ladder.length && sa!.ladder.every(x => typeof x?.from === 'number' && typeof x?.level === 'number')
      ? ladderForGame(sa!.ladder.map(x => ({ from: x.from, level: clampLevel(x.level) })), poe2)
      : da.ladder
  }
  if (!Array.isArray(w.rules)) w.rules = []
  w.rules = w.rules.filter(r => r && typeof r.id === 'number' && Array.isArray(r.conditions) && isPatch(r.patch))
  w.presets = normalizePresets(w.presets, opts)
  if (!w.netDismissed || typeof w.netDismissed !== 'object') w.netDismissed = {}
  if (!Array.isArray(w.noticesOff)) w.noticesOff = []
  if (!w.noticesSeen || typeof w.noticesSeen !== 'object') w.noticesSeen = {}
  if (w.stricterHotkey === undefined) w.stricterHotkey = 'Alt + BracketRight'
  if (w.looserHotkey === undefined) w.looserHotkey = 'Alt + BracketLeft'
  // What only the parts for other filter files read.
  const old = w as unknown as Record<string, unknown>
  delete old.lastVersion
  delete old.savedSourceHash
  delete old.healthDismissed
  delete old.ruleNav
  delete old.savedClusterSig
  landOnOwnFilter(w)
  normalizeProfiles(w)
}

// The old price moves, kept only while a save's signature may count them:
// the usual setting with no moves signs the same as having none.
function keepOldPriceTiers (w: LootFilterWidget) {
  const t = w.priceTiers as Partial<OldPriceTiers> | undefined
  if (!t) return
  const moves = Array.isArray(t.moves) ? t.moves.filter(m => m && typeof m.type === 'string' && typeof m.base === 'string') : []
  if (t.on === false || moves.length) w.priceTiers = { on: t.on !== false, moves }
  else delete w.priceTiers
}

// A filter still set to somebody else's file (or to the reference filter from
// GitHub) becomes our own, with its settings: strictness, rules, presets, build
// rules and profiles all stay. The file it was made from is never written
// again: one that saved over its source saves to "<source> (woke).filter" now.
// Switches our own filter has no control for start as a new filter has them:
// nobody could turn them off again.
export function landOnOwnFilter (w: LootFilterWidget) {
  if (w.ownBase === true || (!w.sourceName && !w.neversink.on)) return
  w.ownBase = true
  w.ownBaseSavePending = true
  w.saveMode = 'copy'
  w.safetyNet = { ...DEFAULT_SAFETY_NET }
  // What moved to a control on the Loot tab goes there first (hideRgb,
  // cheapCurrency and lowMaps, so they stay as they were).
  migrateLootPresets(w.presets)
  const fresh = defaultPresets()
  for (const k of NO_CONTROL) Object.assign(w.presets, { [k]: fresh[k] })
  // Its build type and classes are set on Levelling; only its switch is gone.
  w.presets.weapons.on = fresh.weapons.on
}
const NO_CONTROL = ['quiet', 'beams', 'hideFlasks', 'sixSockets', 'vendorQuality', 'dust', 'hideGear', 'lowTiers', 'cheapCards', 'cheapUniques', 'cheapSplinters'] as const satisfies ReadonlyArray<keyof Presets>

// The name the first profile gets: the file it already saves to, so the list
// says what the game's filter list says.
export function firstProfileName (w: LootFilterWidget): string {
  if (!w.sourceName && !w.neversink?.on) return 'My filter'
  const stem = outputName({ ...w, profile: null }).replace(/\.filter$/i, '').replace(/\s*\(woke\)\s*$/i, '').trim()
  return cleanProfileName(stem) || 'My filter'
}

// Every widget has at least one profile; the one there before profiles came
// keeps its file (and its undo steps, history-file.ts).
export function normalizeProfiles (w: LootFilterWidget) {
  const list = Array.isArray(w.profiles) ? w.profiles : []
  const seen = new Set<number>()
  w.profiles = list.filter(p => {
    if (!p || typeof p.id !== 'number' || !Number.isInteger(p.id) || p.id < 1 || seen.has(p.id) || typeof p.name !== 'string') return false
    seen.add(p.id)
    return true
  })
  for (const p of w.profiles) {
    p.name = cleanProfileName(p.name) || `Profile ${p.id}`
    if (p.data != null && typeof p.data !== 'object') delete p.data
  }
  if (!w.profiles.length) {
    w.profiles = [{ id: 1, name: firstProfileName(w), legacyFile: true }]
    w.activeProfile = 1
  }
  if (!w.profiles.some(p => p.id === w.activeProfile)) {
    // The one in use is the one without a stored copy.
    w.activeProfile = (w.profiles.find(p => !p.data) ?? w.profiles[0]).id
  }
  const top = Math.max(...w.profiles.map(p => p.id))
  if (typeof w.lastProfileId !== 'number' || !(w.lastProfileId >= top)) w.lastProfileId = top
  // The one in use lives on the widget.
  const active = w.profiles.find(p => p.id === w.activeProfile)!
  if (active.data) delete active.data
}

export function editorHotkeyTarget (wmId: number): string {
  return `woke-loot-filter:${wmId}`
}

export function parseEditorHotkeyTarget (target: string): number | null {
  const m = /^woke-loot-filter:(\d+)$/.exec(target)
  return m ? Number(m[1]) : null
}

export function reloadHotkeyTarget (wmId: number): string {
  return `woke-loot-filter:${wmId}:reload`
}

export function parseReloadHotkeyTarget (target: string): number | null {
  const m = /^woke-loot-filter:(\d+):reload$/.exec(target)
  return m ? Number(m[1]) : null
}

export function strictnessHotkeyTarget (wmId: number, dir: 'stricter' | 'looser'): string {
  return `woke-loot-filter:${wmId}:${dir}`
}

export function parseStrictnessTarget (target: string): { wmId: number, dir: 'stricter' | 'looser' } | null {
  const m = /^woke-loot-filter:(\d+):(stricter|looser)$/.exec(target)
  return m ? { wmId: Number(m[1]), dir: m[2] as 'stricter' | 'looser' } : null
}

function isWokeCopy (name: string): boolean {
  return /\(woke\)\.filter$/i.test(name)
}

type OutputOf = Pick<LootFilterWidget, 'sourceName' | 'saveMode' | 'sourceOnline' | 'sourceTitle'> & {
  neversink?: { on: boolean }
  // The profile it saves for; without one, the profile in use (if any).
  profile?: Pick<FilterProfile, 'name' | 'legacyFile'> | null
  profiles?: FilterProfile[]
  activeProfile?: number
}

export function outputName (w: OutputOf): string {
  const profile = w.profile !== undefined ? w.profile : w.profiles?.find(p => p.id === w.activeProfile)
  // A named profile writes "<name> (woke).filter"; the first one keeps the
  // file it had before profiles until it's renamed.
  const named = profile ? cleanProfileName(profile.name) : ''
  if (profile && !profile.legacyFile && named) return `${named} (woke).filter`
  const legacy = legacyOutput(w)
  // The first profile's old file can't be another profile's: two would write one file.
  if (profile && named && w.profiles?.some(p => p.name !== profile.name && !p.legacyFile && `${cleanProfileName(p.name)} (woke).filter`.toLowerCase() === legacy.toLowerCase())) {
    return `${named} (woke).filter`
  }
  return legacy
}

function legacyOutput (w: OutputOf): string {
  if (w.neversink?.on) return NEVERSINK_OUTPUT
  // Our own filter with no file ever picked (a new install).
  if (!w.sourceName) return OWN_OUTPUT
  // Started from an edited copy itself: it stays the copy.
  if (!w.sourceOnline && isWokeCopy(w.sourceName)) return w.sourceName
  if (w.sourceOnline) {
    const safe = (w.sourceTitle || w.sourceName).replace(/[<>:"/\\|?*]+/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 80)
    return `${safe || 'Online filter'} (woke).filter`
  }
  if (w.saveMode === 'overwrite') return w.sourceName
  return w.sourceName.replace(/\.filter$/i, '') + ' (woke).filter'
}
