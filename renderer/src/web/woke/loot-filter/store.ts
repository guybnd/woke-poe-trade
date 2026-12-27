// Builds our own filter with the widget's edits on it, and saves the result.
import { setTuning } from './tuning'
import { computed, onUnmounted, shallowRef, ref, toRaw, watch } from 'vue'
import type { BaseRow } from './weights'
import type { CurrencyItem } from './loot-item'
import { divReset, slotFollows } from './currency-migrate'
import { shownLevel, startCapped, withStart } from './loot-strictness'
import { isPoe2Loot } from './loot-game'
import { leagueStartMode, pricesSettled } from './league-start'
import { activeGame, gameCollection } from '../game'
import { lineFollows } from './weight-settings'
import { MainProcess } from '@/web/background/IPC'
import { hostRequest } from '../shared/host'
import { docStore } from '../shared/doc-store'
import { configTaken } from '../shared/apply-config'
import { customSoundsIn, installPackSounds } from './sounds'
import { DUST_ILVL, applyPresetChanges } from './preset-rules'
import { asShipped, normalizePresets, presetsOn } from './presets'
import { dustBases } from '../disenchant/calc'
import { basesWithoutDust, dustUniques } from '../disenchant/data'
import { clearUndoToasts } from '../ui/layer'
import { isTownLike } from '../campaign/log-parse'
import { onGameLog } from '../shared/game-log'
import { parseFilter, parseFilterCopy, serializeFilter } from './parse'
import { settleDoc } from './match'
import { canNameBase, composeFilter } from './compose'
import { cardFacts, loadCardFacts } from './card-facts'
import { loadOwnTables, ownTables } from './own-lists'
import { affixTable, idGroups, loadAffixTable } from './id-mods'
import { driverSeed } from '../price-insight/seed'
import { baseRankTable, loadBaseRanks } from './base-ranks'
import { defaultsStamp } from './defaults-stamp'
import { autoNote } from './auto-note'
import type { AutoWhy } from './auto-note'
import { gemLinesOf } from './gem-classes'
import type { FilterDoc } from './parse'
import { addEdit, blocksOf, nextEditId, readStyle } from './edits'
import type { EditStatus, FilterEdit, NewFilterEdit, StylePatch } from './edits'
import { clusterPrices, clusterPricesFor, loadClusterPrices } from './cluster-ninja'
import { describeStep, inOrderOf, measureSteps, observe, onlyPriceMode, settingsAt, withoutPriceMode } from './timeline'
import type { Settings } from './timeline'
import type { Presets } from './presets'
import { dropOldSwitches, lostSwitch, markedLikeSave, movedLikeSave } from './loot-presets'
import { levelsOn, outputName } from './widget'
import { ownBaseText } from './own-base'
import { ownBaseText2 } from './own-base2'
import { historyDocFor, isWhole, useFilterHistory, withSave } from './history-file'
import { deleteProfile as dropProfile, switchProfileData } from './profiles'
import type { LootFilterWidget } from './widget'
import { useBuildRuleInput } from './build-input'
import { isDismissed } from './health'
import { describeProblem, validateFilter } from './validate'
import type { FilterProblem } from './validate'
import { useFilterPrices } from './prices'
import { answerReview, lastUndo, normalizeHold, reviewUndo, sameHold, STEP_HOLD_DOC, undoReview } from './step-hold'
import type { PriceReview, ReviewAnswer, ReviewMode, ReviewUndo, StepHold, StepMove } from './step-hold'
import { useMoveLog } from './move-log'
import type { LoggedMove } from './move-log'
import { publishActiveFilter } from './active-filter'
import { LEVEL_IDS, LEVEL_NAMES, clampLevel, ladderTarget, ladderZone, levelForArea, pushArea } from './strictness'
import { toast } from '../ui'
import { overlayOpen } from '../shared/hints'
import { RELOAD_STEPS, newFilePopup } from './new-file'
import { isNoAppName, noAppHeader, noAppName } from './noapp'

// Our own skeleton for this game, at a strictness header.
const skeletonText = (strictness: string) => activeGame.value === 'poe2' ? ownBaseText2(strictness) : ownBaseText(strictness)

// "1 change", "3 changes".
export const countOf = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`

// First line of every file the editor writes; marks a filter as ours.
export const WOKE_MARK = '# WOKE-LOOT-FILTER-EDITOR'

export interface FilterFile { name: string, size: number, mtime: number }

// Short, stable fingerprint of the build rules (kept in config).
function hash (text: string): string {
  let h = 5381
  for (let i = 0; i < text.length; i++) h = ((h << 5) + h + text.charCodeAt(i)) | 0
  return (h >>> 0).toString(36)
}

function stem (name: string): string {
  return name.replace(/\.filter$/i, '')
}

// Takes a getter: Settings replaces the whole config object while the widget
// stays mounted, so a captured object would go stale (edits lost on save).
export function useLootFilter (cfg: () => LootFilterWidget) {
  // The tabs read the tuning's numbers too (tuning.ts), not only the compose.
  watch(() => cfg().presets.currency.tuning, t => setTuning(t), { immediate: true })
  const files = shallowRef<FilterFile[]>([])
  const folder = ref('')
  // Our own skeleton at your strictness, before anything is applied.
  const baseText = shallowRef<string | null>(null)
  const doc = shallowRef<FilterDoc | null>(null)
  const statuses = shallowRef<EditStatus[]>([])
  const buildBlockCount = ref(0)
  // Rare weights (beta): rules written and about how many characters.
  const weightRules = ref(0)
  const weightChars = ref(0)
  const weightBases = shallowRef<BaseRow[]>([])
  // The strictness level the Gear line follows: the one the Strictness
  // slider shows.
  const levelNow = computed(() => shownLevel(cfg().presets.currency, doc.value?.strictness ?? null))
  // A Gear line saved before it followed Strictness (or brought back by an
  // old share code, undo step or profile) stays where it is at the level the
  // filter has, once that's known.
  watch([doc, () => cfg().presets.weights.lineV], () => {
    if (!doc.value || cfg().presets.weights.lineV === 1) return
    lineFollows(cfg().presets.weights, levelNow.value)
    // Not a change of yours: as a step it was one you never made, and after an
    // Undo to an old one it came back on top, so Undo got no further.
    lineFollows(settled.presets.weights, levelNow.value)
  }, { immediate: true })
  // Loot settings saved while every step price moved with Strictness: once
  // the filter's level is known, the steps stay where they are at it and
  // only the min price a slot follows Strictness from then on.
  // Currency weights (beta): rules written, characters, and the priced items.
  const currencyRules = ref(0)
  const currencyChars = ref(0)
  const currencyItems = shallowRef<CurrencyItem[]>([])
  const loading = ref(false)
  // Not mid-load: a profile switch shows the old doc's level until its own loads.
  // PoE 2: prices saved before the Loot tab counted in chaos go back to the
  // defaults, once (currency-migrate.ts divReset).
  watch(() => cfg().presets.currency.divV, () => {
    if (isPoe2Loot() && cfg().presets.currency.divV !== 2) divReset(cfg().presets.currency)
  }, { immediate: true })
  watch([doc, loading, () => cfg().presets.currency.slotV], () => {
    if (doc.value && !loading.value && cfg().presets.currency.slotV !== 1) slotFollows(cfg().presets.currency, doc.value.strictness ?? null)
  }, { immediate: true })
  const saving = ref(false)
  const error = ref<string | null>(null)
  // Rules from the active PoB build; part of what "unsaved" compares.
  const buildInput = useBuildRuleInput()
  const buildSig = computed(() => JSON.stringify(buildInput.value ? [buildInput.value, cfg().buildRules] : null))
  // The safety net's current list is part of the file too.
  const safetyList = shallowRef<string>('')
  // What the presets added (some lists follow prices).
  const presetList = shallowRef<string>('')
  // The Loot tab's rules, hashed (compose.ts lootSig): prices step these.
  const lootSig = ref('')
  // The app's shipped defaults (defaults-stamp.ts): an update that changes
  // them writes the file again by itself. Read after the base ranks load.
  // The app's version counts too: each update writes the file once.
  // '0.0.00000' is IPC's placeholder before the main process answers.
  const appVersion = () => { const v = MainProcess.version?.value; return v && v !== '0.0.00000' ? v : '' }
  const defaultsSig = () => defaultsStamp(baseRankTable(), hash, appVersion())
  // The last build had everything the Loot tab's steps need (compose).
  const lootReady = ref(false)
  const prices = useFilterPrices(() => cfg().presets.currency.notAvg ?? [], () => cfg().presets.currency.bossIn ?? [])
  // League start mode (league-start.ts): in a new league's first days every
  // currency shows and Strictness is capped. PoE 2's keepGameNames, once
  // loaded (see load).
  const gameNames = shallowRef<((d: FilterDoc) => number) | null>(null)
  let keepsBase: ((base: string) => boolean) | null = null
  const startClock = ref(Date.now())
  const settledIn = ref<string | null>(null)
  const startTimer = setInterval(() => { startClock.value = Date.now() }, 10 * 60 * 1000)
  onUnmounted(() => { clearInterval(startTimer) })
  const leagueStart = computed(() => {
    const league = prices.currentLeague.value ?? null
    return leagueStartMode({
      game: activeGame.value,
      league,
      startedAt: prices.startedAt?.value ?? null,
      // This league's poe.ninja lines only (none yet: not settled).
      items: prices.league?.value === league ? prices.items?.value ?? [] : [],
      offIn: cfg().presets.currency.startOff ?? null,
      settledIn: settledIn.value,
      now: startClock.value
    })
  })
  const startCap = computed(() => leagueStart.value?.cap ?? null)
  // Settled once, settled for the league (this run): a median move crossing
  // 15% back and forth mustn't flip the filter on and off.
  watch(() => [prices.currentLeague.value, prices.league?.value, prices.items?.value] as const, ([league, snap, items]) => {
    if (league && snap === league && settledIn.value !== league && pricesSettled(items ?? [])) settledIn.value = league
  }, { immediate: true })
  // The Loot settings as they apply now: league start mode's cap on.
  const liveCurrency = computed(() => withStart(cfg().presets.currency, startCap.value))
  // The level the Gear line follows: the one the Strictness slider shows,
  // no stricter than league start mode's cap.
  const lineLevel = computed(() => shownLevel(startCapped(liveCurrency.value, doc.value?.strictness ?? null), doc.value?.strictness ?? null))
  // Turned off for this league from the chip.
  function leagueStartOff () {
    const league = prices.currentLeague.value
    if (league) cfg().presets.currency.startOff = league
  }
  // Bases for the dust preset's price rule, only while it's on.
  const dustList = computed(() => {
    const d = cfg().presets.dust
    if (!d.on || !d.fromPrices || !prices.items.value.length) return null
    return dustBases(dustUniques(), prices.items.value, d.line, DUST_ILVL, basesWithoutDust())
  })
  // woke: the level is part of the file as well.
  const sourceSig = () => ['own', cfg().neversink.level]
  // The price moves the signatures counted while the editor could still open
  // other filter files. Saves from then hold them, so 'old' (adoptOldSave)
  // counts them in; since, there are none.
  const oldMoves = (as: SigAs, inUse: boolean) => {
    const t = as === 'old' ? cfg().priceTiers : undefined
    const league = prices.currentLeague.value
    const list = (t?.moves ?? []).filter(m => !inUse || (t?.on !== false && (!m.league || !league || m.league === league)))
    return list.map(m => [m.type, m.base, m.from, m.to])
  }
  // The look strip counts only while it changes something, so saves from
  // before it existed don't read as changed. How prices update saves by
  // itself, so it isn't in here. as: 'write' is how a save marks them; 'now'
  // lists the same settings in the order that save had them (a restart or
  // Discard puts them in the usual order, which isn't a change); 'old' as
  // well, with the choice that save had counted in (adoptOldSave).
  type SigAs = 'write' | 'now' | 'old'
  const presetsLikeSave = (saved?: Presets) => {
    const mine = withoutPriceMode(cfg().presets)
    // The Loot tab marking the old presets as carried over isn't a change.
    // Nor is what an app update moved by itself in the saved settings.
    return saved ? movedLikeSave(markedLikeSave(mine, saved), saved) : mine
  }
  // Null while no preset is on.
  const presetsSig = (as: SigAs) => {
    const saved = as === 'write' ? undefined : toRaw(cfg().savedSettings?.presets)
    const now = presetsLikeSave(saved)
    if (!presetsOn(now as Presets)) return null
    const review = as === 'old' ? saved?.currency?.review : undefined
    const p = saved ? inOrderOf(saved, review ? { ...now, currency: { ...now.currency, review } } : now) : now
    // Cluster prices count once you change them, like the look strip; keys
    // keep their order, so saves from before them still match.
    return Object.fromEntries(Object.entries(p).filter(([k]) => !asShipped(p, k)))
  }
  const extraSig = (as: SigAs = 'now', list = presetList.value) => {
    const parts: unknown[] = [oldMoves(as, true), cfg().safetyNet.on ? safetyList.value : '']
    // Only when used, so turning these features on doesn't flag old saves.
    if (cfg().rules.length) parts.push(cfg().rules)
    const presets = presetsSig(as)
    if (presets) parts.push(presets, list)
    // The tuning changes the skeleton too, presets or not.
    if (cfg().presets.currency.tuning) parts.push(cfg().presets.currency.tuning)
    parts.push(sourceSig())
    return hash(JSON.stringify(parts))
  }
  const signature = (as: SigAs = 'now', list?: string) => JSON.stringify([cfg().edits, hash(buildSig.value), extraSig(as, list)])
  // PoE 2's presets added no rules up to 1.330.46. Boots with movement speed
  // does now: a save from before, with that switch on, differs only by the rule
  // the update brought, which isn't a change of yours. 'old': one that also
  // counted how prices update (adoptOldSave).
  const onlyNewPresetRule = () => isPoe2Loot() && !levelUnsaved() && (signature('now', '[]') === savedEdits.value || signature('old', '[]') === savedEdits.value)
  // An update dropped a switch with no control that the last save had on: the
  // rules it wrote are gone too, which isn't a change of yours either.
  const droppedSwitch = () => {
    const saved = toRaw(cfg().savedSettings?.presets)
    return !!saved && !levelUnsaved() && lostSwitch(cfg().presets, saved)
  }
  // Everything you changed, leaving out what follows prices by itself.
  const userSig = (as: SigAs = 'now') => hash(JSON.stringify([cfg().edits, buildSig.value, as !== 'old' || cfg().priceTiers?.on !== false, oldMoves(as, false), cfg().rules, cfg().sourceName, cfg().sourceOnline, cfg().saveMode, presetsSig(as), sourceSig(), cfg().presets.currency.tuning ?? null]))
  // The build part is only known once the build file is read, so start from
  // what the last save used.
  const startSig = () => JSON.stringify([cfg().edits, cfg().savedBuildSig ?? hash(buildSig.value), cfg().savedExtraSig ?? extraSig()])
  const savedEdits = ref(startSig())
  // A save from when the Prices tab's choice still counted as a change, or
  // from when price moves did: marked as today's saves are, so neither reads
  // as unsaved.
  let oldSaveChecked = false
  function adoptOldSave () {
    if (oldSaveChecked || (cfg().savedSettings?.presets?.currency?.review === undefined && !cfg().priceTiers)) return
    const user = userSig()
    const all = signature()
    if (cfg().savedUserSig != null && cfg().savedUserSig === userSig('old')) cfg().savedUserSig = user
    if (savedEdits.value === signature('old')) {
      savedEdits.value = all
      if (cfg().savedExtraSig != null) cfg().savedExtraSig = extraSig()
    }
    oldSaveChecked = savedEdits.value === all && (cfg().savedUserSig == null || cfg().savedUserSig === user)
    if (oldSaveChecked) delete cfg().priceTiers
  }
  // woke: until a save records it, an old config counts as saved if its edits
  // match what the last save wrote. The slider moved strictness and nothing
  // saved it yet.
  const levelUnsaved = () => levelsOn(cfg()) && cfg().savedLevel != null && cfg().savedLevel !== cfg().neversink.level
  // The level the loaded base was read at: a save writes that one, even while
  // a newer level is still loading.
  let baseLevel: number | null = null
  // withLevel false: only your edits (a held strictness isn't an "edit" to warn about).
  const userDirty = (withLevel = true) => {
    if (withLevel && levelUnsaved()) return true
    const saved = cfg().savedUserSig
    if (saved != null) return saved !== userSig()
    try { return JSON.stringify(JSON.parse(savedEdits.value)[0]) !== JSON.stringify(cfg().edits) } catch { return false }
  }
  // Writing the file with nobody asking: only over a file this editor has saved
  // before, with nothing of yours unsaved, and with all your changes in place.
  function mayAutoSave (): boolean {
    return cfg().savedExtraSig != null && !userDirty() && failed.value.every(s => s.unnamed)
  }

  // Prices this old say little: warn, and write nothing from them.
  const STALE_HOURS = 24
  const TOO_OLD_HOURS = 72
  const now = ref(Date.now())
  const nowTimer = setInterval(() => { now.value = Date.now() }, 10 * 60 * 1000)
  const priceAgeHours = computed(() => prices.updatedAt?.value != null ? (now.value - prices.updatedAt.value) / 3600000 : null)
  const pricesStale = computed(() => (priceAgeHours.value ?? 0) >= STALE_HOURS)
  const pricesTooOld = computed(() => (priceAgeHours.value ?? 0) >= TOO_OLD_HOURS)
  // Problems found by the last save attempt.
  const problems = shallowRef<FilterProblem[]>([])
  const safetyCount = ref(0)
  // Of those, bases caught only as small stacks: the Prices list doesn't show them.
  const safetyStackCount = ref(0)
  // The file has a newer net list than the game has loaded.
  const netWaitsForReload = ref(false)
  // No prices to judge by: the net is on its last list, or empty.
  // PoE 1's net reads `safety`, PoE 2's `net2` (prices.ts): either is prices.
  const netPrices = () => prices.safety.value != null || prices.net2?.value != null
  const netWithoutPrices = computed(() => cfg().safetyNet.on && !netPrices() && doc.value != null)
  const lastSaved = ref<number | null>(null)

  // AreaLevel conditions use the level of the last map/zone entered.
  const areaLevel = ref<number | null>(null)
  // Town or hideout (null until Client.txt shows an area change).
  const inSafeZone = ref<boolean | null>(null)
  // A saved filter waiting for you to press Reload now.
  const pendingReload = ref(false)
  let remindedOfReload = false
  // Why the file was written by itself since the game last loaded it (new
  // prices, an app update...), for the dock's Reload note and the town reminder.
  const autoWhy = ref<AutoWhy[]>([])
  let remindedOfAuto = false
  function holdReload () {
    pendingReload.value = true
    remindedOfReload = false
  }
  // How to use a filter that's saved but not reloaded, for a short note.
  const reloadHint = () => cfg().reloadHotkey ? `Press ${cfg().reloadHotkey} to use it.` : 'Click its dock icon to use it.'
  // The area line is written while the loading screen is still up; wait until
  // the zone has loaded.
  const RELOAD_AFTER_LOAD_MS = 4000
  let reloadTimer: ReturnType<typeof setTimeout> | undefined
  // Area levels of the last few maps (or campaign zones), for the strictness ladder.
  const recentAreas = shallowRef<number[]>([])
  // What the ladder would pick now, whether or not it's paused.
  const ladderPick = computed(() => recentAreas.value.length ? levelForArea(cfg().strictAuto.ladder, Math.max(...recentAreas.value)) : null)
  const stopLog = onGameLog((lines) => {
    for (const { ev } of lines) {
      if (ev?.kind !== 'area') continue
      const safe = /town/i.test(ev.areaId) || isTownLike(ev.areaId)
      inSafeZone.value = safe
      if (!safe) {
        areaLevel.value = ev.areaLevel
        if (ladderZone(ev.areaId)) recentAreas.value = pushArea(recentAreas.value, ev.areaLevel)
      }
      clearTimeout(reloadTimer)
      if (safe) {
        // The game rewrites its config now and then, so this is when a filter
        // it couldn't load shows up.
        readGameFilter().catch(() => {})
        reloadTimer = setTimeout(() => {
          if (inSafeZone.value !== true) return
          // The ladder switches only here, in town or hideout, never mid-map.
          if (followLadder()) return
          // A reminder only. GGG's macro rules need every command to come from
          // a key press or click, so a log line or timer must never send one.
          if (pendingReload.value && !remindedOfReload) {
            remindedOfReload = true
            // One reminder covers the writes made by itself too.
            remindedOfAuto = true
            if (newInGame.value) noteNewFile()
            else toast(`Loot filter saved. ${reloadHint()}`)
          } else if (netWaitsForReload.value && cfg().reloadViaChat && !remindedOfAuto) {
            // Written by itself ("when am I supposed to get a prompt?"):
            // once, until the game loads it.
            remindedOfAuto = true
            if (newInGame.value) noteNewFile()
            else toast(`${autoNote(autoWhy.value)} ${reloadHint()}`)
          }
        }, RELOAD_AFTER_LOAD_MS)
      }
    }
  })
  onUnmounted(() => {
    stopLog()
    clearTimeout(reloadTimer)
    clearInterval(nowTimer)
    if (settleTimer) settle()
    clearTimeout(sourceDocTimer)
    flushHistory()
  })

  const dirty = computed(() => signature() !== savedEdits.value || levelUnsaved())
  const failed = computed(() => statuses.value.filter(s => !s.ok))
  // poe.ninja's gem lines: the Loot tab's gem bands.
  const gemLines = computed(() => gemLinesOf(prices.items.value))
  // Divination cards' set sizes and folds: starts the read, gives what's there.
  function cardsNow () {
    loadCardFacts()
    return cardFacts.value
  }
  // The Loot tab's own item lists and guesses: starts the read, gives what's there.
  function ownNow () {
    loadOwnTables()
    return ownTables.value
  }

  // Identified gear's mod lists (Rare weights): starts the read, gives what's
  // there, from the price check's list of valuable mods.
  // Kept while the table, the list and the three mod rows' points stay (every
  // rebuild asked again, and only those go in).
  let idsKept: { t: unknown, key: string, groups: ReturnType<typeof idGroups> } | null = null
  function idsNow () {
    loadAffixTable()
    const t = affixTable.value
    if (!t) return null
    const m = cfg().presets.weights.mult
    const key = JSON.stringify([driverSeed.value, m.ig1, m.ig2, m.ig3])
    if (idsKept?.t !== t || idsKept.key !== key) idsKept = { t, key, groups: idGroups(t, driverSeed.value, m) }
    return idsKept.groups
  }

  // A filter text with everything applied: build rules, your edits and the
  // safety net. The editor's own doc, and the preview's
  // other strictness levels, are made this way.
  // Sticky steps (step-hold.ts): the prices items counted at, in their own
  // file. Until it's read, builds don't use it, and don't write it.
  const stepHold = shallowRef<StepHold | null>(null)
  // PoE 2's held prices are in chaos from 2026-12-19 (loot-numbers2.ts), marked u: 2. Saved
  // before, they're exalts or 200ths of a divine: dropped, so every item starts from today's price
  // and no move is made up of the change of unit (with the steps' reset).
  const holdInUnits = (v: unknown) => !isPoe2Loot() || (v != null && typeof v === 'object' && (v as { u?: unknown }).u === 2)
  // PoE 2's file is its own.
  const holdFile = docStore<StepHold | null>({
    collection: () => gameCollection(STEP_HOLD_DOC.collection), key: STEP_HOLD_DOC.key, parse: v => holdInUnits(v) ? normalizeHold(v) : null, empty: () => null
  })
  let stepHoldRead = false
  let stepHoldTimer: ReturnType<typeof setTimeout> | undefined
  watch(holdFile.ready, () => {
    stepHold.value = holdFile.value.value
    stepHoldRead = true
    if (baseText.value != null && cfg().presets.currency.on) rebuild()
  }, { flush: 'sync' })
  holdFile.load().catch(() => {})
  // Review price moves (step-hold.ts): what waits on the Prices tab, and
  // what you kept, as the last build of the written filter found them.
  const priceReview = shallowRef<PriceReview[]>([])
  const reviewCount = computed(() => cfg().presets.currency.review ? priceReview.value.filter(m => !m.kept && m.snoozed == null).length : 0)
  // What moves next by itself, as the last build of the written filter found
  // it, and the log of what moved (move-log.ts).
  const priceSoon = shallowRef<StepMove[]>([])
  const moveLog = useMoveLog(() => gameCollection('loot-filter'), hostRequest as unknown as (op: string, args: Record<string, unknown>) => Promise<unknown>)
  const logged = (m: Pick<StepMove, 'key' | 'name' | 'cat' | 'from' | 'to' | 'ref' | 'live'>, w: LoggedMove['w'], at: number): LoggedMove =>
    ({ k: m.key, n: m.name, c: m.cat, f: m.from, t: m.to, a: m.ref, b: m.live, w, at })
  // What each answer put in the log, for its Undo.
  const undoLogs = new WeakMap<ReviewUndo, LoggedMove[]>()
  // Your answers, newest last, for Undo on the Prices tab.
  const priceUndo = shallowRef<ReviewUndo[]>([])
  // Apply, Keep, Let it move or Ask me later. The filter then follows like
  // any price change: written by itself when nothing of yours is unsaved.
  // `soon`: applied from Moving soon, for that list's own Undo.
  const soonUndos = new WeakSet<ReviewUndo>()
  function answerPrices (moves: ReadonlyArray<Pick<PriceReview, 'key' | 'live'>>, how: ReviewAnswer, soon = false) {
    if (!stepHold.value || !moves.length) return
    const entry = reviewUndo(stepHold.value, moves.map(m => m.key))
    if (soon) soonUndos.add(entry)
    priceUndo.value = [...priceUndo.value.filter(u => u.league === stepHold.value!.league).slice(-19), entry]
    // Apply and Keep go in the log; Ask me later and Let it move don't.
    // Undo takes them back out.
    if (how === 'apply' || how === 'keep') {
      // A waiting move, or one from Moving soon applied before its price held.
      const rows = new Map<string, Pick<StepMove, 'key' | 'name' | 'cat' | 'from' | 'to' | 'ref' | 'live'>>([...priceSoon.value, ...priceReview.value].map(r => [r.key, r]))
      const now = Date.now()
      const list = moves.flatMap(m => { const r = rows.get(m.key); return r ? [logged({ ...r, live: m.live }, how === 'apply' ? 'you' : 'kept', now)] : [] })
      undoLogs.set(priceUndo.value[priceUndo.value.length - 1], list)
      moveLog.append(stepHold.value.league, list).catch(() => {})
    }
    saveStepHold(answerReview(stepHold.value, moves, how))
    if (baseText.value != null) rebuild()
  }
  // Only this league's answers: one from before a league switch can't be undone.
  const canUndoPrices = computed(() => lastUndo(priceUndo.value, stepHold.value) >= 0)
  // The last answer was an Apply from Moving soon.
  const canUndoSoon = computed(() => { const at = lastUndo(priceUndo.value, stepHold.value); return at >= 0 && soonUndos.has(priceUndo.value[at]) })
  function undoPrices () {
    const at = lastUndo(priceUndo.value, stepHold.value)
    if (at < 0 || !stepHold.value) return
    const last = priceUndo.value[at]
    priceUndo.value = priceUndo.value.filter((_, i) => i !== at)
    const logs = undoLogs.get(last)
    if (logs) { undoLogs.delete(last); moveLog.remove(last.league, logs).catch(() => {}) }
    saveStepHold(undoReview(stepHold.value, last))
    if (baseText.value != null) rebuild()
  }
  function saveStepHold (next: StepHold | null) {
    if (!next || sameHold(stepHold.value, next)) return
    stepHold.value = next
    clearTimeout(stepHoldTimer)
    stepHoldTimer = setTimeout(writeStepHold, 2000)
  }
  function writeStepHold () {
    clearTimeout(stepHoldTimer)
    stepHoldTimer = undefined
    holdFile.update(() => isPoe2Loot() && stepHold.value ? { ...toRaw(stepHold.value), u: 2 } : toRaw(stepHold.value)).catch(() => {})
  }

  // `save`: this is the filter that gets written, so what sticky steps held
  // is kept; a comparison at another strictness only reads it.
  function compose (text: string, opts: { noStart?: boolean, save?: boolean } = {}) {
    // The snapshot's own league: after a league switch the old one's prices
    // linger until the new ones are read, and must not seed the new league.
    const league = prices.league?.value ?? null
    const holdOn = stepHoldRead && league != null && league === prices.currentLeague.value && prices.lootLookup?.value != null
    const c = composeFilter(text, {
      presets: cfg().presets,
      rules: cfg().rules,
      edits: cfg().edits,
      buildRules: cfg().buildRules,
      build: buildInput.value,
      safetyNet: cfg().safetyNet,
      // Read only when used: each is a computed over the whole price snapshot,
      // and reading one makes the rebuild follow it.
      prices: {
        lookup: prices.lookup.value,
        loot: cfg().presets.currency.on ? prices.lootLookup.value : null,
        safety: cfg().safetyNet.on ? prices.safety.value : null,
        pricedTypes: cfg().safetyNet.on ? prices.pricedTypes?.value : null,
        net2: cfg().safetyNet.on ? prices.net2?.value : null,
        chance: cfg().presets.chancing.on ? prices.chance?.value ?? null : null,
        divine: cfg().presets.chancing.on ? prices.chanceDivine?.value ?? null : null
      },
      dustList: dustList.value,
      // Items you once told the safety net to leave hidden.
      heldBack: v => isDismissed(cfg().netDismissed, v),
      stackHeld: (group, base) => cfg().netDismissed[`${group.type}|${base}`] != null,
      clusterPrices: clusterPricesFor(prices.currentLeague.value),
      // Read when the Loot tab's prices are on (a rebuild follows the read).
      cards: cfg().presets.currency.on ? cardsNow() : null,
      gems: cfg().presets.currency.on ? gemLines.value : null,
      own: cfg().presets.currency.on ? ownNow() : null,
      ids: cfg().presets.weights.on ? idsNow() : null,
      game: activeGame.value,
      gameNames: gameNames.value,
      // Another level to compare with: as it is, without league start's cap.
      startCap: opts.noStart ? null : startCap.value,
      stepHold: holdOn ? { hold: stepHold.value, league: league!, now: Date.now(), review: cfg().presets.currency.review ?? false, doubt: prices.doubt } : null,
      lootSig: opts.save === true
    })
    if (opts.save) {
      // Logged before the hold is saved: the next build no longer sees them as moves.
      if (c.stepHold && c.priceMoved.length) moveLog.append(c.stepHold.league, c.priceMoved.map(m => logged(m, 'auto', m.at))).catch(() => {})
      saveStepHold(c.stepHold)
      priceReview.value = c.priceReview
      priceSoon.value = c.priceSoon
      // Built with sticky steps (and review) and our own lists in: a file the
      // Loot tab may write by itself. Before that, startup or a league switch.
      lootReady.value = holdOn && ownTables.value != null
    }
    return c
  }

  // Own rules and presets as last built, to rebuild when the UI edits them.
  let builtRulesSig = ''
  const rulesSig = () => JSON.stringify([cfg().rules, cfg().presets])

  function rebuild () {
    if (baseText.value == null) { doc.value = null; return }
    builtRulesSig = rulesSig()
    const c = compose(baseText.value, { save: true })
    buildBlockCount.value = c.buildCount
    weightRules.value = c.weightRules
    weightChars.value = c.weightChars
    weightBases.value = c.weightBases
    currencyRules.value = c.currencyRules
    currencyChars.value = c.currencyChars
    currencyItems.value = c.currencyItems
    safetyCount.value = c.netCount
    safetyStackCount.value = c.netStackCount
    safetyList.value = c.netList
    // Only a change: this runs often and the config is watched.
    if (c.netFresh && JSON.stringify(cfg().safetyNet.last) !== JSON.stringify(c.netFresh)) cfg().safetyNet.last = c.netFresh
    lootSig.value = c.lootSig ? hash(c.lootSig) : ''
    presetList.value = c.presetSig
    statuses.value = cfg().edits.map(e => c.results.get(e.id)!)
    // Our own filter has no NeverSink tiers: a change saved against one never
    // fits again, so it goes (a clean slate, no new homes). Changes on our own
    // rules (woke->...) stay: those come and go with prices.
    const stale = new Set(statuses.value.filter(s => !s.ok && !s.unnamed && !s.edit.type.startsWith('woke->')).map(s => s.edit.id))
    if (stale.size) {
      cfg().edits = cfg().edits.filter(e => !stale.has(e.id))
      statuses.value = statuses.value.filter(s => !stale.has(s.edit.id))
    }
    adoptOldSave()
    doc.value = settleDoc(c.doc)
    publishActiveFilter(api)
  }

  // The filter to compare the preview with: the base as it came, or another
  // strictness level with all your changes on it.
  async function compareDoc (against: 'untouched' | number): Promise<FilterDoc | null> {
    if (against === 'untouched') return baseText.value != null ? settleDoc(parseFilterCopy(baseText.value)) : null
    return settleDoc(compose(skeletonText(LEVEL_IDS[clampLevel(against)]), { noStart: true }).doc)
  }

  // ---- the step-by-step list of changes ----

  const currentSettings = (c = cfg()): Settings => {
    return { edits: c.edits, rules: c.rules, presets: c.presets }
  }
  // A plain copy: rules and presets are changed in place by their editors.
  // Read raw: going through the config's reactive proxies costs several times more.
  const copySettings = (): Settings => JSON.parse(JSON.stringify(currentSettings(toRaw(cfg()))))
  // What the settings were at the last recorded step. Changes are gathered for a
  // moment, so dragging a slider is one step and not fifty.
  const TIMELINE_WAIT_MS = 500
  let settled = copySettings()
  // The first change would size every saved step; do that while idle.
  const idle = typeof requestIdleCallback === 'function' ? requestIdleCallback : (f: () => void) => setTimeout(f, 2000)
  // Undo steps and save points live in their own file; older settings held them.
  const history = useFilterHistory({
    read: () => {
      const c = toRaw(cfg()) as Partial<{ timeline: unknown, history: unknown }>
      return { timeline: c.timeline, history: c.history }
    },
    drop: () => {
      const c = cfg() as Partial<{ timeline: unknown, history: unknown }>
      delete c.timeline
      delete c.history
    }
  }, undefined, historyDocFor(cfg().activeProfile ?? 1, gameCollection('loot-filter')))
  const timeline = history.timeline
  history.ready.then(() => idle(() => measureSteps(toRaw(timeline.value)))).catch(() => {})
  // Writes a change still waiting (quitting, or the widget going away),
  // after recording a step that hadn't settled yet; and the sticky steps, so
  // an Apply or Keep just before quitting stays answered.
  const flushHistory = () => {
    if (stepHoldTimer) writeStepHold()
    if (settleTimer) settle()
    if (history.pending()) history.flush().catch(() => {})
  }
  let settleTimer: ReturnType<typeof setTimeout> | undefined

  function sourceParsed (): FilterDoc | null {
    if (baseText.value == null) return null
    // With your presets on it: bigger labels aren't a change to reset, tier by tier.
    const presets = JSON.stringify(cfg().presets)
    if (sourceDoc?.text !== baseText.value || sourceDoc.presets !== presets) {
      const doc = parseFilterCopy(baseText.value)
      applyPresetChanges(doc, cfg().presets)
      sourceDoc = { text: baseText.value, presets, doc }
    }
    // Only wanted while you're making changes: let it go when idle.
    clearTimeout(sourceDocTimer)
    sourceDocTimer = setTimeout(() => { sourceDoc = null }, SOURCE_DOC_IDLE_MS)
    return sourceDoc.doc
  }

  function sourceLook (type: string, tier: string): StylePatch {
    const doc = sourceParsed()
    if (!doc) return {}
    const blocks = blocksOf(doc, type, tier)
    const b = blocks.find(x => !x.disabled) ?? blocks[0]
    return b ? readStyle(b.actions) : {}
  }

  let sourceDoc: { text: string, presets: string, doc: FilterDoc } | null = null
  const SOURCE_DOC_IDLE_MS = 30_000
  let sourceDocTimer: ReturnType<typeof setTimeout> | undefined

  function settle () {
    clearTimeout(settleTimer)
    settleTimer = undefined
    // The saved steps are still loading: this step goes on top of them.
    if (!history.isLoaded()) {
      settleTimer = setTimeout(settle, TIMELINE_WAIT_MS)
      return
    }
    const now = copySettings()
    history.setTimeline(observe(toRaw(timeline.value), settled, now, describeStep(settled, now, sourceLook)))
    settled = now
  }

  // Settings swapped in a whole new config: that's not a change of yours.
  watch([cfg, configTaken], () => {
    clearTimeout(settleTimer)
    settled = copySettings()
  }, { flush: 'sync' })

  // Counts every change to the settings, before it settles into a step: an
  // Alt+F card watches it to see a change put back straight away (card-undo.ts).
  const settingsRev = shallowRef(0)
  watch(() => JSON.stringify(currentSettings()), (json) => {
    settingsRev.value++
    if (JSON.stringify(settled) === json) return
    clearTimeout(settleTimer)
    settleTimer = setTimeout(settle, TIMELINE_WAIT_MS)
  })

  // Back or forward to `at` steps in. Keeps the file as it is until you save.
  function goToStep (at: number) {
    settle()
    const t = timeline.value
    if (at < 0 || at > t.steps.length || at === t.at) return
    const part = settingsAt(t, at)
    const c = cfg()
    // Only how prices update: just that goes back, so nothing reads as unsaved.
    if (t.steps.slice(Math.min(at, t.at), Math.max(at, t.at)).every(onlyPriceMode)) {
      putPriceMode(part.presets?.currency.review)
      delete part.presets
    }
    if (part.edits) c.edits = part.edits
    if (part.rules) c.rules = part.rules
    if (part.presets) c.presets = dropOldSwitches(normalizePresets(part.presets, { restored: true }))
    history.setTimeline({ ...t, at })
    settled = copySettings()
    clearUndoToasts()
    rebuild()
  }

  function putPriceMode (mode: ReviewMode | undefined) {
    const c = cfg().presets.currency
    if (mode) c.review = mode
    else delete c.review
  }
  // How prices update (the Prices tab): saved by itself and at work at once. A
  // step of its own, so Undo takes back only this.
  function setPriceMode (mode: ReviewMode) {
    if ((cfg().presets.currency.review ?? false) === mode) return
    settle()
    putPriceMode(mode)
    if (baseText.value != null) rebuild()
    settle()
  }

  // Back to a copy taken earlier (an Alt+F card's own Undo). The change is
  // observed like any other, so it reads as an undo when it is one.
  function restoreSettings (to: Settings) {
    const c = cfg()
    const copy = JSON.parse(JSON.stringify(to)) as Settings
    c.edits = copy.edits
    c.rules = copy.rules
    c.presets = dropOldSwitches(normalizePresets(copy.presets, { restored: true }))
    clearUndoToasts()
    rebuild()
    clearTimeout(settleTimer)
    settle()
  }

  // The newest undo step in effect (0: none), so the footer can list what
  // came after the last save.
  const stepTsNow = () => timeline.value.steps[timeline.value.at - 1]?.ts ?? 0
  // Your changes since the last save, newest first, as the undo list words them.
  const unsavedSteps = computed(() => {
    const t = timeline.value
    const from = cfg().savedStepTs ?? 0
    const out = t.steps.slice(0, t.at).filter(x => x.ts > from && !onlyPriceMode(x)).map(x => ({ ts: x.ts, label: x.label })).reverse()
    if (levelUnsaved()) out.unshift({ ts: -1, label: `Strictness: ${LEVEL_NAMES[cfg().savedLevel!] ?? '?'} → ${LEVEL_NAMES[cfg().neversink.level] ?? '?'}` })
    return out
  })
  // The newest step Undo takes back, or null.
  const lastStep = computed(() => timeline.value.steps[timeline.value.at - 1]?.label ?? null)
  // An earlier copy with how prices update as you have it: that's saved already.
  function withPriceModeNow (p: Presets): Presets {
    const { review } = cfg().presets.currency
    const presets = withoutPriceMode(p)
    return review ? { ...presets, currency: { ...presets.currency, review } } : presets
  }
  // Back to what the last save wrote: one step, so Undo brings it all back.
  // Null when there's no save to go back to.
  function discardUnsaved (): (() => void) | null {
    const to = cfg().savedSettings
    if (!to) return null
    settle()
    const before = copySettings()
    // A strictness the slider moved goes back too, without saving.
    const lvlBefore = levelUnsaved() ? cfg().neversink.level : null
    restoreSettings({ ...to, presets: withPriceModeNow(to.presets) })
    if (lvlBefore != null) setLevel(cfg().savedLevel!, { hold: true, keepMult: true }).catch(() => {})
    return () => {
      restoreSettings(before)
      if (lvlBefore != null) setLevel(lvlBefore, { hold: true, keepMult: true }).catch(() => {})
    }
  }

  const undoStep = () => { settle(); if (timeline.value.at > 0) goToStep(timeline.value.at - 1) }
  const redoStep = () => { settle(); if (timeline.value.at < timeline.value.steps.length) goToStep(timeline.value.at + 1) }

  // Cluster jewel prices come in their own request.
  watch(clusterPrices, () => { if (baseText.value != null) rebuild() })
  watch(startCap, () => { if (baseText.value != null) rebuild() })
  watch(() => cfg().ownBase, () => { if (!switching.value) load().catch(() => {}) })
  watch(ownTables, () => { if (baseText.value != null && cfg().presets.currency.on) rebuild() })
  watch([affixTable, driverSeed], () => { if (baseText.value != null && cfg().presets.weights.on) rebuild() })
  watch([prices.currentLeague, () => baseText.value != null], ([league, loaded]) => { if (loaded) loadClusterPrices(league) })

  // Price index updates, or settings that change the net: refresh.
  watch(() => [prices.lookup.value, prices.safety.value, prices.net2?.value, cfg().safetyNet.on, cfg().safetyNet.minChaos, cfg().netDismissed, prices.currentLeague.value], () => {
    if (baseText.value != null) rebuild()
  })

  async function listFiles () {
    try {
      const res = await (hostRequest('filter-list', { dir: cfg().folder }) as Promise<{ dir: string, files: FilterFile[] }>)
      folder.value = res.dir
      files.value = res.files
    } catch (e) {
      error.value = `Can't read the filter folder: ${(e as Error).message}`
    }
  }

  // What the game has selected (production_Config.ini).
  const gameFilter = shallowRef<{ name: string | null, loaded: boolean | null }>({ name: null, loaded: null })

  // A profile switch is under way (switchProfile): strictness waits.
  const switching = ref(false)
  // Switches strictness and saves. Returns Undo, or null if nothing was saved.
  // hold: the editor's slider: loads the level so you see what it changes, but
  // leaves the file alone; Save + reload or Discard decides.
  let levelSwitch = 0
  async function setLevel (level: number, opts: { auto?: boolean, hold?: boolean, keepMult?: boolean } = {}): Promise<(() => void) | null> {
    const ns = cfg().neversink
    if (!levelsOn(cfg()) || switching.value) return null
    const profile = cfg().activeProfile
    const before = ns.level
    const next = clampLevel(level)
    if (next === before) return null
    const mine = ++levelSwitch
    ns.level = next
    // A multiplier set on a filter file's own level would keep Loot where it
    // was while the hotkeys and the ladder move the level: ours decides now.
    const cur = cfg().presets.currency
    const hadMult = cur.mult
    // keepMult: Discard (and its Undo) put back the presets as saved, the
    // multiplier with them; clearing it here would leave Unsaved on.
    if (!opts.keepMult) cur.mult = null
    // Not saved: the multiplier comes back with the level (levelNotSwitched).
    const keep = () => { if (hadMult != null && cfg().activeProfile === profile && cur.mult == null) cur.mult = hadMult }
    await load()
    // A newer switch (a second key press) saves its own level. Going by the switch,
    // not the level: A, B, A has this load's rules out of date with the level right.
    if (mine !== levelSwitch || cfg().activeProfile !== profile) return null
    if (opts.hold) {
      // The file still holds the level it had: from now on that's "saved".
      if (cfg().savedLevel == null) cfg().savedLevel = before
      return () => { setLevel(before, { hold: true }).then(keep).catch(() => {}) }
    }
    if (!doc.value || !await save({ auto: opts.auto })) { keep(); return null }
    return () => { setLevel(before).then(keep).catch(() => {}) }
  }

  // Hotkey / button: one step, which pauses the ladder until you resume it.
  async function stepLevel (dir: 1 | -1) {
    if (switching.value) return
    const ns = cfg().neversink
    if (!levelsOn(cfg())) {
      toast('Your loot filter isn\'t set up yet. Open the editor to start it.')
      return
    }
    const next = clampLevel(ns.level + dir)
    if (next === ns.level) {
      toast(`Loot filter is already ${LEVEL_NAMES[next]}`)
      return
    }
    const before = ns.level
    const wasPaused = cfg().strictAuto.paused
    if (cfg().strictAuto.on) cfg().strictAuto.paused = true
    const mine = levelSwitch + 1
    const hadEdits = userDirty(false)
    const undo = await setLevel(next).catch(() => null)
    // A newer key press took over: that one tells.
    if (mine !== levelSwitch) return
    if (!undo) {
      await levelNotSwitched(before, wasPaused, next)
      return
    }
    toast(`Loot filter: ${LEVEL_NAMES[next]}${cfg().strictAuto.on && !wasPaused ? ' · auto strictness paused' : ''}${hadEdits ? '. Your unsaved edits were saved with it.' : ''}${newInGame.value && !hadEdits ? '.' : ''}${newFileHint()}`, {
      undo: () => { cfg().strictAuto.paused = wasPaused; undo() }
    })
  }

  // A switch that didn't save: back to the level the game file still is, so
  // the next try (a key press, the ladder in the next town) switches again.
  async function levelNotSwitched (before: number, wasPaused: boolean, next: number) {
    const why = error.value
    cfg().neversink.level = before
    cfg().strictAuto.paused = wasPaused
    await load().catch(() => {})
    toast(`Couldn't switch to ${LEVEL_NAMES[next]}.${why ? ` ${why}` : ''}`)
  }

  // The dock card: a level you picked. Picking what the ladder wants isn't taking
  // over from it. The reload waits for your click on the card: this can come from
  // a timer (scrolling), and GGG's rules don't allow a chat command from one.
  async function pickLevel (level: number) {
    if (switching.value) return
    const ns = cfg().neversink
    const auto = cfg().strictAuto
    const next = clampLevel(level)
    if (!levelsOn(cfg())) return
    if (next === ns.level) {
      if (auto.on && auto.paused && ladderPick.value === next) auto.paused = false
      // The slider's held level, picked on the card: that's a yes, save it.
      if (levelUnsaved() && doc.value) await save({ auto: true }).catch(() => false)
      return
    }
    const before = ns.level
    const wasPaused = auto.paused
    const hadEdits = userDirty(false)
    if (auto.on) auto.paused = ladderPick.value !== next
    const mine = levelSwitch + 1
    const undo = await setLevel(next, { auto: true }).catch(() => null)
    if (mine !== levelSwitch) return
    if (!undo) {
      // Neither saved nor loaded: the card goes back to what the game file still is.
      const why = error.value
      ns.level = before
      auto.paused = wasPaused
      await load().catch(() => {})
      toast(`Couldn't switch to ${LEVEL_NAMES[next]}.${why ? ` ${why}` : ''}`)
      return
    }
    if (hadEdits) {
      toast(`Loot filter: ${LEVEL_NAMES[next]}. Your unsaved edits were saved with it.`, { undo: () => { auto.paused = wasPaused; undo() } })
    } else if (!cfg().reloadViaChat) {
      toast(`Loot filter: ${LEVEL_NAMES[next]}. Reload it in the game's options to use it.`)
    }
  }

  function resumeLadder () {
    cfg().strictAuto.paused = false
    followLadder()
  }

  let ladderHeldFor: number | null = null

  // In town or hideout: switch to what the ladder says for recent maps.
  // Returns true when it started a switch. It saves the file; the reload waits
  // for you to press Reload now.
  function followLadder (): boolean {
    const ns = cfg().neversink
    if (!levelsOn(cfg()) || !doc.value || saving.value || switching.value) return false
    const target = ladderTarget(cfg().strictAuto, recentAreas.value)
    if (target == null || target === ns.level) return false
    // woke: a switch saves, and you haven't said these are ready for the game.
    if (userDirty()) {
      if (ladderHeldFor !== target) toast(`Auto strictness wants ${LEVEL_NAMES[target]}, but waits until you save your changes.`)
      ladderHeldFor = target
      return false
    }
    ladderHeldFor = null
    const top = Math.max(...recentAreas.value)
    const before = ns.level
    const wasPaused = cfg().strictAuto.paused
    const mine = levelSwitch + 1
    setLevel(target, { auto: true }).catch(() => null).then(async undo => {
      if (mine !== levelSwitch) return
      if (!undo) {
        await levelNotSwitched(before, wasPaused, target)
        return
      }
      toast(`Loot filter: ${LEVEL_NAMES[target]}, for area level ${top} maps.${cfg().reloadViaChat ? ` ${reloadHint()}` : ''}`, {
        undo: () => { cfg().strictAuto.paused = true; undo() }
      })
    }).catch(() => {})
    return true
  }

  async function readGameFilter () {
    try {
      gameFilter.value = await hostRequest('game-filter', {})
      // The game loaded it, so it's in its list.
      const { name, loaded } = gameFilter.value
      if (name && loaded) listed(`${stem(name)}.filter`)
    } catch {}
  }
  // The game's config file is only rewritten now and then, so after we've
  // sent /itemfilter it may still name the old filter: don't nag about that.
  const sentOver = ref<string | null>(null)
  // Our copy exists, so /itemfilter has something to load.
  const outputSaved = computed(() => lastSaved.value != null || files.value.some(f => f.name === outputName(cfg())))
  // An update's new defaults held back by changes of yours: the dock says
  // so until you save or undo them.
  const updateWaits = computed(() => Boolean(doc.value) && baseText.value != null && outputSaved.value &&
    baseRankTable().r1.length > 0 && defaultsSig() !== cfg().savedDefaultsSig && userDirty())

  // woke: the filter the game judges drops by. That's the file in the game
  // folder as of the last reload, not `doc`: your unsaved edits and new prices
  // aren't in it, and a save the game hasn't reloaded yet isn't either. Kept
  // only while it differs from `doc`, read only when asked.
  const gameDoc = shallowRef<FilterDoc | null>(null)
  // The game's version, taken from the file before a save it won't reload
  // overwrote it. Parsed on demand into gameDoc.
  let gameText: string | null = null
  let gameRead: 'idle' | 'reading' | 'failed' = 'idle'
  let gameReadFailedAt = 0
  // A read that a save or load overtook must not land.
  let gameSeq = 0
  // Saved, but the game hasn't reloaded it yet.
  const gameBehind = computed(() => netWaitsForReload.value || pendingReload.value)
  // The file itself is older than `doc`: only a save brings it up to date.
  const gameFileOld = computed(() => dirty.value)
  const gameFileStale = computed(() => outputSaved.value && (gameFileOld.value || gameBehind.value))
  function gameFileDoc (): FilterDoc | null {
    if (!gameFileStale.value) return null
    if (gameDoc.value) return gameDoc.value
    if (gameText != null) {
      gameDoc.value = settleDoc(parseFilter(gameText))
      gameText = null
      return gameDoc.value
    }
    if (gameRead === 'failed' && Date.now() - gameReadFailedAt > 60_000) gameRead = 'idle'
    if (gameRead === 'idle') {
      gameRead = 'reading'
      const seq = gameSeq
      hostRequest('filter-read', { dir: cfg().folder, name: outputName(cfg()) })
        .then(({ text }) => {
          if (seq !== gameSeq) return
          gameDoc.value = settleDoc(parseFilter(text))
          gameRead = 'idle'
        })
        .catch(() => {
          if (seq !== gameSeq) return
          gameRead = 'failed'
          gameReadFailedAt = Date.now()
        })
    }
    return null
  }
  function forgetGameFile () {
    gameSeq++
    gameDoc.value = null
    gameText = null
    gameRead = 'idle'
  }
  // Nothing to tell apart any more, or another file: let the copy go.
  watch(gameFileStale, (stale) => { if (!stale) forgetGameFile() })
  watch(() => outputName(cfg()), () => { forgetGameFile() })
  // The game's selected filter isn't the one we save to.
  const wrongFilterInGame = computed(() => {
    const name = gameFilter.value.name
    if (!name || !doc.value || !outputSaved.value || name === sentOver.value) return false
    // The game writes a local filter with its extension.
    return stem(outputName(cfg())).toLowerCase() !== stem(name).toLowerCase()
  })

  // woke: loads can overlap (two strictness steps in a row). Only the newest
  // one may set the text, or the editor could end up on the level you just left.
  let loadSeq = 0

  async function load () {
    const seq = ++loadSeq
    forgetGameFile()
    // Our own base ranks, read by the gear rules: there before the first build.
    await loadBaseRanks()
    if (seq !== loadSeq) return
    recallNewFile().catch(() => {})
    // PoE 2's filter is always our own (compose writes PoE 2's skeleton).
    if (activeGame.value === 'poe2' && !cfg().ownBase) cfg().ownBase = true
    // and names only what the game knows (its own list, loaded on demand).
    if (activeGame.value === 'poe2' && !gameNames.value) {
      import('./poe2/filter-names').then(m => {
        gameNames.value = (d: FilterDoc) => m.keepGameNames(d)
        keepsBase = base => m.keepsBase(base)
        // Built again once the names are in, so a save never writes a name
        // the game refuses.
        m.loadFilterNames().then(() => { rebuild() }).catch(() => {})
      }).catch(e => { console.warn('[loot filter] PoE 2 names', e) })
    }
    if (!cfg().ownBase) {
      // Never set up: the editor offers our own filter.
      await listFiles()
      return
    }
    // Nothing to read or download: the skeleton at the level you picked, with
    // every woke rule on top.
    error.value = null
    prices.wantPrices()
    loadClusterPrices(prices.currentLeague.value)
    loading.value = false
    baseLevel = cfg().neversink.level
    baseText.value = skeletonText(LEVEL_IDS[clampLevel(baseLevel)])
    rebuild()
    readGameFilter().catch(() => {})
    // Just moved here from another filter (widget.ts landOnOwnFilter): written
    // once, so the game's file matches what the editor shows.
    if (cfg().ownBaseSavePending) {
      delete cfg().ownBaseSavePending
      if (cfg().savedExtraSig != null) save({ auto: true }).catch(() => {})
    }
  }

  // How many tiers of its group list each base in the filter as it came, to
  // tell moves apart from a chain of one move.
  let listings: { text: string, tiers: Map<string, Set<string>> } | null = null
  function separateMoves (e: NewFilterEdit | FilterEdit): boolean {
    if (e.kind !== 'move' || baseText.value == null) return false
    if (listings?.text !== baseText.value) {
      const tiers = new Map<string, Set<string>>()
      for (const b of parseFilterCopy(baseText.value).blocks) {
        for (const c of b.conditions) {
          if (c.key !== 'BaseType' || c.op !== '==' || !b.type || !b.tier) continue
          for (const v of c.values) {
            const key = `${b.type}|${v}`
            if (!tiers.has(key)) tiers.set(key, new Set())
            tiers.get(key)!.add(b.tier)
          }
        }
      }
      listings = { text: baseText.value, tiers }
    }
    return (listings.tiers.get(`${e.type}|${e.base}`)?.size ?? 0) > 1
  }

  function edit (e: NewFilterEdit | FilterEdit) {
    cfg().edits = addEdit(cfg().edits, { ...e, id: nextEditId() } as FilterEdit, { separateMoves: separateMoves(e) })
    rebuild()
  }

  // Adds an edit and returns a function that takes it back out (for Undo).
  function editWithUndo (e: NewFilterEdit | FilterEdit): () => void {
    const before = cfg().edits
    edit(e)
    return () => { cfg().edits = before; rebuild() }
  }

  // Several edits as one step (a drag of several bases), one Undo.
  function editsWithUndo (list: Array<NewFilterEdit | FilterEdit>): () => void {
    const before = cfg().edits
    let edits = before
    for (const e of list) edits = addEdit(edits, { ...e, id: nextEditId() } as FilterEdit, { separateMoves: separateMoves(e) })
    cfg().edits = edits
    rebuild()
    return () => { cfg().edits = before; rebuild() }
  }

  // Any change to the config (own rules, presets, an imported code) as one
  // step with Undo: `change` mutates, the snapshot puts it back.
  function changeWithUndo (change: (c: LootFilterWidget) => void): () => void {
    const c = cfg()
    const before = JSON.stringify({ edits: c.edits, rules: c.rules, presets: c.presets })
    change(c)
    rebuild()
    return () => {
      const b = JSON.parse(before)
      const now = cfg()
      now.edits = b.edits
      now.rules = b.rules
      now.presets = b.presets
      rebuild()
    }
  }

  // Points a failed edit at another rule.
  function replaceEdit (next: FilterEdit) {
    cfg().edits = cfg().edits.map(e => e.id === next.id ? next : e)
    rebuild()
  }

  // Returns a function that puts the edit back (for the Undo toast).
  function removeEdit (id: number) {
    const before = cfg().edits
    cfg().edits = before.filter(e => e.id !== id)
    rebuild()
    return () => { cfg().edits = before; rebuild() }
  }

  function header (): string[] {
    return [
      WOKE_MARK,
      `# woke-poe-trade's own loot filter, ${LEVEL_NAMES[cfg().neversink.level]}, with ${countOf(cfg().edits.length, 'change')}.`,
      '# This file is rewritten on every save from the loot filter editor; change it there.',
      ''
    ]
  }

  function pushHistory (written: Settings) {
    // A save right at startup waits for the saved points to load.
    if (!history.isLoaded()) {
      history.ready.then(() => pushHistory(written)).catch(() => {})
      return
    }
    const was = history.saves.value
    const saves = withSave(was, written, (before, after) => describeStep(before, after, sourceLook))
    if (saves !== was) history.setSaves(saves)
  }

  // Puts your filter back as it was at an earlier save: whatever that point holds.
  function restore (ts: number) {
    const point = history.saves.value.find(h => h.ts === ts)
    if (!point) return () => {}
    settle()
    const before = copySettings()
    restoreSettings(isWhole(point) ? { ...point, presets: withPriceModeNow(point.presets) } : { ...before, edits: point.edits })
    return () => { restoreSettings(before) }
  }

  // reloadNow: you pressed Save + reload, so it reloads wherever you are. Saves
  // you didn't ask to reload (quick fixes) follow reloadWhenSafe. auto: nobody
  // pressed anything (the ladder), so it never sends; see the log handler above.
  // Saves run one at a time: two quick fixes in a row must not race for the
  // same temp file, and the last one writes the latest edits.
  let saveQueue: Promise<unknown> = Promise.resolve()
  // Steps when prices moved a list while a file was being written: the writes
  // that follow prices look again then, as they turned the move down mid-save.
  const movedInWrite = ref(0)
  // follow: a write of rules that follow prices by themselves (the Loot
  // tab's steps, cluster prices), which never read as unsaved.
  // why: what a write nobody asked for brings (the dock's Reload note says it).
  function save (opts: { reloadNow?: boolean, noReload?: boolean, auto?: boolean, follow?: boolean, why?: AutoWhy } = {}): Promise<boolean> {
    const run = saveQueue.then(() => saveNow(opts))
    saveQueue = run.catch(() => {})
    return run
  }

  async function saveNow (opts: { reloadNow?: boolean, noReload?: boolean, auto?: boolean, follow?: boolean, why?: AutoWhy }): Promise<boolean> {
    if (!doc.value || baseText.value == null) return false
    // Queued behind other saves: look again now it's this one's turn.
    if (opts.noReload && ((!dirty.value && !opts.follow) || !mayAutoSave())) return false
    // A follow-up write another one already made (the Loot tab and the net
    // can both ask in one go).
    if (opts.follow && !dirty.value && lootSig.value === (cfg().savedLootSig ?? '') && defaultsSig() === cfg().savedDefaultsSig) return false
    problems.value = validateFilter(doc.value)
    if (problems.value.length) {
      error.value = `Not saved, the game would reject it: ${describeProblem(problems.value[0])}${problems.value.length > 1 ? ` (and ${problems.value.length - 1} more)` : ''}`
      return false
    }
    saving.value = true
    error.value = null
    try {
      const name = outputName(cfg())
      // Pack sounds the filter uses go into the folder first, so the game finds them.
      await installPackSounds(customSoundsIn(doc.value), cfg().folder).catch(() => {
        toast('Couldn\'t copy the sound files into your filter folder, so those rules will be silent.')
      })
      // What this write holds, taken now: an edit made while it runs is not in
      // the file and must still read as unsaved.
      const written = {
        sig: signature('write'),
        build: hash(buildSig.value),
        extra: extraSig('write'),
        user: userSig('write'),
        loot: lootSig.value,
        net: safetyList.value,
        defaults: defaultsSig(),
        settings: copySettings(),
        stepTs: stepTsNow(),
        level: baseLevel ?? cfg().neversink.level,
        // The prices it's built from: none in the snapshot keeps the last stamp.
        pricesAt: prices.lookup.value ? prices.updatedAt?.value ?? null : null,
        // The league it's for, prices or not: a save after switching league is
        // that league's file now.
        pricesLeague: (prices.lookup.value ? prices.league?.value : null) ?? prices.currentLeague.value ?? null
      }
      // Everything this write brings, whoever asked for it: one write carries
      // prices and new defaults alike, and the others then
      // find nothing left to write.
      const brought: AutoWhy[] = [
        ...(opts.why ? [opts.why] : []),
        ...(written.loot !== (cfg().savedLootSig ?? '') ? ['prices' as const] : []),
        ...(written.defaults !== cfg().savedDefaultsSig ? ['update' as const] : [])
      ]
      // A save the game won't reload now overwrites the version it still
      // uses: keep that version first, unless it's already kept.
      // As reloadInGame decides: held outside town unless forced.
      const reloadsNow = !opts.noReload && !opts.auto && cfg().reloadViaChat &&
        (opts.reloadNow === true || !cfg().reloadWhenSafe || inSafeZone.value === true)
      const behind = !reloadsNow && outputSaved.value
      if (behind && !gameDoc.value && gameText == null) {
        const seq = gameSeq
        const old = await hostRequest('filter-read', { dir: cfg().folder, name }).then(r => r.text, () => null)
        if (seq === gameSeq && old != null) gameText = old
      }
      const text = serializeFilter(doc.value, header())
      const res = await hostRequest('filter-write', { dir: cfg().folder, name, text })
      fileText = hash(`${name}\n${text}`)
      // A file the game hasn't listed yet: "/itemfilter" would fail with
      // "Failed to load Item Filter" until its filter list is refreshed.
      if (res?.created) notListed(name)
      if (!behind) forgetGameFile()
      savedEdits.value = written.sig
      cfg().savedBuildSig = written.build
      cfg().savedExtraSig = written.extra
      cfg().savedLootSig = written.loot
      cfg().savedDefaultsSig = written.defaults
      cfg().savedUserSig = written.user
      cfg().savedSettings = written.settings
      cfg().savedStepTs = written.stepTs
      cfg().savedLevel = written.level
      if (written.pricesAt) cfg().savedPricesAt = written.pricesAt
      if (written.pricesLeague) cfg().savedPricesLeague = written.pricesLeague
      delete cfg().priceTiers
      pushHistory(written.settings)
      lastSaved.value = Date.now()
      if (safetyList.value !== written.net || lootSig.value !== written.loot) movedInWrite.value++
      if (opts.noReload) {
        if (!netWaitsForReload.value) { remindedOfAuto = false; autoWhy.value = [] }
        netWaitsForReload.value = true
        const add = brought.filter((w, i) => !autoWhy.value.includes(w) && brought.indexOf(w) === i)
        if (add.length) autoWhy.value = [...autoWhy.value, ...add]
      } else {
        netWaitsForReload.value = false
        if (newInGame.value && !res?.created) await listedSince(name)
        if (newInGame.value) {
          // Saving again isn't a sign that the game's list was reloaded: the
          // command waits for your word, and the dock card keeps the steps.
          if (cfg().reloadViaChat) holdReload()
          if (res?.created || opts.reloadNow) tellNewFile()
        } else if (cfg().reloadViaChat) {
          if (opts.auto) holdReload()
          else reloadInGame(opts.reloadNow === true)
        }
      }
      for (const wait of [8000, 60000]) setTimeout(() => { readGameFilter().catch(() => {}) }, wait)
      return true
    } catch (e) {
      error.value = `Couldn't save: ${(e as Error).message}`
      return false
    } finally {
      saving.value = false
    }
  }

  // Files this app created while the game ran: the game may not list them yet.
  // Only a Reload press sends "/itemfilter" for one, and only once you've been
  // told about the Reload it needs first.
  const unlisted = ref<Array<{ file: string, told: boolean }>>([])
  const unlistedFile = (name: string) => unlisted.value.find(u => u.file === name.toLowerCase())
  function listed (name: string) {
    if (!unlistedFile(name)) return
    unlisted.value = unlisted.value.filter(u => u.file !== name.toLowerCase())
    if (popupFile === name.toLowerCase()) closePopup()
    hostRequest('filter-unlisted', { dir: cfg().folder, name, listed: true }).catch(() => {})
  }
  function notListed (name: string) {
    unlisted.value = [...unlisted.value.filter(u => u.file !== name.toLowerCase()), { file: name.toLowerCase(), told: false }]
  }
  // The game may have it by now, and then there's nothing to ask: reloaded and
  // picked in its options, or started again since.
  async function listedSince (name: string) {
    await readGameFilter()
    if (!unlistedFile(name)) return
    const res = await hostRequest('filter-unlisted', { dir: cfg().folder, name }).catch(() => null)
    if (res?.unlisted === false) listed(name)
  }
  // Made before the app restarted, with the same game still open: the Reload
  // card comes back with its steps.
  async function recallNewFile () {
    const name = outputName(cfg())
    if (unlistedFile(name)) return
    const res = await hostRequest('filter-unlisted', { dir: cfg().folder, name }).catch(() => null)
    if (!res?.unlisted || unlistedFile(name)) return
    notListed(name)
    if (cfg().reloadViaChat && name === outputName(cfg())) holdReload()
    // Refreshed since, and the game has loaded it.
    await readGameFilter()
    if (!unlistedFile(name)) pendingReload.value = false
  }
  // The file we save to is one of them.
  const newInGame = computed(() => unlistedFile(outputName(cfg())) != null)
  // The file the pop-up on screen is about.
  let popupFile: string | null = null
  function closePopup () {
    if (popupFile == null) return
    popupFile = null
    newFilePopup.value = null
  }
  let gone = false
  onUnmounted(() => { gone = true; closePopup() })
  // The steps the game needs first: a pop-up while the overlay is open, a
  // short note when it can't be clicked.
  function tellNewFile () {
    const name = outputName(cfg())
    const file = unlistedFile(name)
    if (!file || gone) return
    if (!overlayOpen.value) { noteNewFile(); return }
    file.told = true
    popupFile = file.file
    newFilePopup.value = {
      name: stem(name),
      onDock: cfg().reloadViaChat,
      done: () => {
        closePopup()
        // Another profile since: only this file is known to the game now.
        if (!cfg().reloadViaChat || outputName(cfg()) !== name) listed(name)
        else reloadInGame(true)
      }
    }
  }
  // The steps on the end of a toast that takes the note's place.
  const newFileHint = () => newInGame.value && !newFilePopup.value ? ` To use it, ${RELOAD_STEPS}.` : ''
  function noteNewFile () {
    const file = unlistedFile(outputName(cfg()))
    if (file) file.told = true
    // The pop-up is already up, or waiting for the overlay to open again.
    if (file && popupFile === file.file && newFilePopup.value) return
    toast(`Saved as a new filter file, which the game can't see yet: ${RELOAD_STEPS}, then ${cfg().reloadViaChat ? 'press Reload now' : 'pick it in that list'}.`, { ms: 15000 })
  }

  // One chat command, sent because you pressed something. Unless forced,
  // reloadWhenSafe holds it outside town/hideout until you press Reload now.
  function reloadInGame (force = false) {
    const fresh = unlistedFile(outputName(cfg()))
    if (fresh) {
      if (!force || !fresh.told) {
        holdReload()
        if (force) tellNewFile()
        return
      }
      listed(fresh.file)
    }
    if (!force && cfg().reloadWhenSafe && inSafeZone.value !== true) {
      holdReload()
      return
    }
    pendingReload.value = false
    sendReload()
  }

  // The no-app copy (noapp.ts): one Strictness looser, in its own file. Never touches your
  // woke filter or what the game uses (unless use is set). The level you pick as it is, no
  // league start loosening: the copy outlives those days.
  const exportingNoApp = ref(false)
  async function exportNoApp (pick?: number): Promise<{ name: string, level: number, created: boolean, leagueStart: boolean } | null> {
    if (!doc.value || baseText.value == null || exportingNoApp.value) return null
    exportingNoApp.value = true
    try {
      const from = clampLevel(cfg().neversink.level)
      const level = clampLevel(Math.min(pick ?? from, from))
      const out = settleDoc(compose(skeletonText(LEVEL_IDS[level]), { noStart: true }).doc)
      const problems = validateFilter(out)
      if (problems.length) throw new Error(`the game would reject it: ${describeProblem(problems[0])}`)
      await installPackSounds(customSoundsIn(out), cfg().folder).catch(() => {})
      const name = noAppName(outputName(cfg()))
      const start = leagueStart.value != null
      const at = Date.now()
      const league = prices.league?.value ?? prices.currentLeague.value ?? null
      const head = noAppHeader({
        at,
        league,
        level: LEVEL_NAMES[level],
        from: level !== from ? LEVEL_NAMES[from] : null,
        pricesAt: prices.lookup.value ? prices.updatedAt?.value ?? null : null,
        leagueStart: start
      })
      const res = await hostRequest('filter-write', { dir: cfg().folder, name, text: serializeFilter(out, head) })
      cfg().noApp = { name, at, level, league }
      // A new file: the game can't load it until its filter list is refreshed.
      // Exported again before that refresh, it still can't.
      if (res?.created) notListed(name)
      return { name, level, created: unlistedFile(name) != null, leagueStart: start }
    } catch (e) {
      toast(`Couldn't save the offline copy: ${(e as Error).message}`)
      return null
    } finally {
      exportingNoApp.value = false
    }
  }

  // Another filter file in the game, from a click (the no-app copy's Use it now).
  function useFilter (name: string) {
    const text = `/itemfilter ${stem(name)}`
    asked.push({ text, folder: cfg().folder, version: '', at: Date.now() })
    MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'paste-in-chat', text, immediate: true } })
  }

  // The game is on the no-app copy, not your woke filter.
  const gameOnNoApp = computed(() => wrongFilterInGame.value && isNoAppName(gameFilter.value.name))

  const reloadCommand = () => `/itemfilter ${stem(outputName(cfg()))}`

  // Filter commands just asked for and not known lost, oldest first. A lost one
  // is heard of within a second. One with an id goes back to waiting here when
  // it's lost; the others get a note on screen.
  interface Asked { id?: string, text: string, folder: string, version: string, at: number }
  let asked: Asked[] = []
  let reloads = 0
  const ASKED_MS = 5000
  // What the file holds: a changed one is reloaded however soon it follows the last.
  let fileText = ''
  function sendReload () {
    netWaitsForReload.value = false
    // The game moves to the file as it is now.
    forgetGameFile()
    sentOver.value = gameFilter.value.name
    const line = { id: `filter-reload:${++reloads}`, text: reloadCommand(), version: fileText }
    const at = Date.now()
    asked = asked.filter(a => at - a.at < ASKED_MS)
    asked.push({ ...line, folder: cfg().folder, at })
    MainProcess.sendEvent({
      name: 'CLIENT->MAIN::user-action',
      // Right away: extra presses can't pile up and fire later, mid-fight.
      payload: { action: 'paste-in-chat', ...line, immediate: true }
    })
  }

  // The game didn't have focus, so the command never went out: still waiting,
  // unless the last one that did go out brings it the file as it is now.
  const chatDropped = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
    if (topic !== 'chat-dropped') return
    const { id, text } = data as { id?: string, text: string }
    const lost = asked.find(a => a.id === id && a.text === text)
    if (!lost) return
    const now = Date.now()
    asked = asked.filter(a => a !== lost && now - a.at < ASKED_MS)
    // Another filter or folder was picked meanwhile.
    const isMine = (a: Asked) => a.text === reloadCommand() && a.folder === cfg().folder
    if (id == null || !isMine(lost)) return
    const last = asked.at(-1)
    const gotOlder = last != null && isMine(last)
    if (gotOlder && last.version === fileText) return
    // An older save of it did go out: the game is still on this filter.
    if (!gotOlder) sentOver.value = null
    holdReload()
  })
  onUnmounted(() => { chatDropped.abort() })

  // woke: the net's list lives in the file, so a new list has to reach the file
  // or the game keeps judging by old prices. Only when nothing of yours is
  // unsaved; the reload still waits for town.
  watch(() => [safetyList.value, prices.currentLeague.value, movedInWrite.value], () => {
    if (!cfg().safetyNet.on || !netPrices() || baseText.value == null) return
    if (!outputSaved.value || !dirty.value || !mayAutoSave()) return
    // Nobody pressed anything, so nothing gets typed into chat for this.
    save({ noReload: true, why: 'net' }).catch(() => {})
  }, { flush: 'post' })

  // The Loot tab's steps reach the file by themselves, like the net, when
  // nothing of yours is unsaved: a price that moves an item (after its
  // day, or your Apply in review mode) reaches the file by itself. Never
  // "unsaved": it follows prices, as the net does.
  // Also when your unsaved changes go (Discard): a move held back by them.
  watch(() => [lootSig.value, dirty.value, lootReady.value, movedInWrite.value] as const, ([sig]) => {
    if (!sig || sig === cfg().savedLootSig || baseText.value == null) return
    // Only on live prices with sticky steps in: before that the Loot tab runs
    // on guesses, or on today's prices with no hold (or review) applied.
    if (!cfg().presets.currency.on || !lootReady.value || prices.lootLookup?.value == null || pricesTooOld.value) return
    if (!outputSaved.value || dirty.value || !mayAutoSave()) return
    save({ noReload: true, follow: true, why: 'prices' }).catch(() => {})
  }, { flush: 'post' })

  // An update shipped new defaults (base ranks, tuning): they reach the file
  // by themselves, as prices do, when nothing of yours is unsaved. What you
  // set stays: the file is built from your settings. A config from before
  // this (no stamp yet) takes the first one, so today's update reaches it too.
  // Not before the prices are in: a write then would leave the Loot tab's
  // rules out (the same wait as the Loot tab's own writes above).
  watch(() => [doc.value, loading.value, lootReady.value] as const, ([d, busy]) => {
    if (!d || busy || baseText.value == null) return
    if (!baseRankTable().r1.length || defaultsSig() === cfg().savedDefaultsSig) return
    if (cfg().presets.currency.on && (!lootReady.value || prices.lootLookup?.value == null || pricesTooOld.value)) return
    if (!outputSaved.value || (dirty.value && !onlyNewPresetRule() && !droppedSwitch()) || !mayAutoSave()) return
    save({ noReload: true, follow: true, why: 'update' }).catch(() => {})
  }, { flush: 'post' })

  // Cluster jewel prices: poe.ninja updates hourly; so do these while the editor's filter is loaded.
  const clusterTimer = setInterval(() => { if (baseText.value != null) loadClusterPrices(prices.currentLeague.value) }, 30 * 60 * 1000)
  onUnmounted(() => { clearInterval(clusterTimer) })

  watch(rulesSig, (sig) => { if (baseText.value != null && sig !== builtRulesSig) rebuild() })

  // A new active build, or a rule switched on or off: show it right away.
  watch(buildSig, () => { if (baseText.value != null) rebuild() })

  // woke: named filter profiles (profiles.ts). Switching saves the one you
  // leave, brings the other one in with its own undo steps, and (unless told
  // not to) saves it and has the game load it, as Save does.
  async function switchProfile (id: number, opts: { gameToo?: boolean } = {}): Promise<boolean> {
    const c = cfg()
    if (switching.value || id === c.activeProfile || !c.profiles.some(p => p.id === id)) return false
    switching.value = true
    // A load or strictness switch still running belongs to the one you leave:
    // it must not land in the other.
    loadSeq++
    levelSwitch++
    const leaving = c.activeProfile
    let mySeq = -1
    try {
      // The step you were making goes on the one you leave.
      await history.ready.catch(() => {})
      if (settleTimer) settle()
      // Its file is brought up to date only when nothing of yours is unsaved
      // (prices moved); your unsaved changes stay in the profile, as they are.
      if (doc.value && baseText.value != null && dirty.value) {
        await save({ noReload: true }).catch(() => false)
      }
      await saveQueue
      if (cfg().activeProfile !== leaving || !switchProfileData(c, id)) return false
      // Taken from the profile, as on start.
      savedEdits.value = startSig()
      oldSaveChecked = false
      settled = copySettings()
      lastSaved.value = null
      closePopup()
      pendingReload.value = false
      netWaitsForReload.value = false
      problems.value = []
      sentOver.value = null
      ladderHeldFor = null
      clearUndoToasts()
      baseText.value = null
      doc.value = null
      // The loading look, not the empty one, while the other one loads.
      loading.value = true
      await history.switchTo(historyDocFor(id, gameCollection('loot-filter')))
      settled = copySettings()
      // load() takes the next number; a newer load (a key press) owns the flag.
      mySeq = loadSeq + 1
      await load()
      if (opts.gameToo !== false && doc.value && cfg().activeProfile === id) await save()
      return true
    } finally {
      if (mySeq === -1 || loadSeq === mySeq) loading.value = false
      switching.value = false
    }
  }

  // A profile not in use goes, with its undo steps. Its .filter file stays.
  function deleteProfile (id: number): boolean {
    if (!dropProfile(cfg(), id)) return false
    // Ids are never used again (lastProfileId), so a leftover file can't
    // hand its steps to a new profile.
    hostRequest('doc-delete', historyDocFor(id, gameCollection('loot-filter'))).catch(() => {})
    return true
  }

  const api = {
    get config () { return cfg() },
    prices,
    safetyCount,
    safetyStackCount,
    netWithoutPrices,
    netWaitsForReload,
    autoWhy,
    updateWaits,
    pricesStale,
    priceAgeHours,
    problems,
    stepHold,
    priceReview,
    priceSoon,
    moveLog,
    reviewCount,
    answerPrices,
    priceUndo,
    canUndoPrices,
    canUndoSoon,
    undoPrices,
    setPriceMode,
    // The change being gathered becomes its step now (a key pressed before it settles).
    settleSteps: () => { if (settleTimer) settle() },
    settingsNow: copySettings,
    // Whether an item can have a rule of its own: the filter knows its name.
    canName: (base: string) => canNameBase(base, cfg().presets.currency.on ? ownNow() : null, activeGame.value === 'poe2', keepsBase),
    settingsRev,
    restoreSettings,
    describeChange: (before: Settings, after: Settings) => describeStep(before, after, sourceLook),
    undoStep,
    unsavedSteps,
    lastStep,
    discardUnsaved,
    redoStep,
    // Undo steps and save points (their own file, not the settings).
    timeline,
    saves: history.saves,
    get historyReady () { return history.ready },
    switchProfile,
    deleteProfile,
    switching,
    flushHistory,
    sourceLook,
    editWithUndo,
    // Something you changed is not saved yet (not counting price drift).
    userDirty,
    editsWithUndo,
    changeWithUndo,
    compareDoc,
    restore,
    gameFilter,
    wrongFilterInGame,
    gameOnNoApp,
    exportNoApp,
    exportingNoApp,
    useFilter,
    setLevel,
    stepLevel,
    pickLevel,
    ladderPick,
    resumeLadder,
    buildInput,
    buildBlockCount,
    weightRules,
    weightChars,
    weightBases,
    lineLevel,
    leagueStart,
    liveCurrency,
    leagueStartOff,
    currencyRules,
    currencyChars,
    currencyItems,
    files,
    folder,
    doc,
    statuses,
    failed,
    loading,
    saving,
    error,
    dirty,
    lastSaved,
    areaLevel,
    inSafeZone,
    pendingReload,
    newInGame,
    newFileHint,
    outputSaved,
    gameFileDoc,
    gameFileOld,
    listFiles,
    load,
    edit,
    removeEdit,
    replaceEdit,
    save,
    reloadInGame
  }
  return api
}

export type LootFilterStore = ReturnType<typeof useLootFilter>
