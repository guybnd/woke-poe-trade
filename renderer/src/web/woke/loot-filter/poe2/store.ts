// PoE 2's loot filter: NeverSink's PoE 2 filter from GitHub at your strictness,
// your changes on top, written to "NeverSink 2 (woke).filter" in
// Documents\My Games\Path of Exile 2 (main picks the game's folder).
import { computed, onUnmounted, ref, shallowRef, toRaw, watch } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { hostRequest } from '../../shared/host'
import { onGameLog } from '../../shared/game-log'
import { parseFilter, serializeFilter } from '../parse'
import { describeProblem, validateFilter } from '../validate'
import { SAFETY_RULE_TYPE } from '../safety'
import { buildRuleBlocks2 } from './build-rules2'
import type { BuildRuleInput } from '../build-rules'
import type { FilterDoc } from '../parse'
import { droppedNames, loadFilterNames } from './filter-names'
import { applyEdits2, clampPatch, editCount, editsSig, header2 } from './edits'
import { DEFAULT_BG, DEFAULT_FONT, DEFAULT_TEXT, readStyle } from '../edits'
import type { StylePatch } from '../edits'
import { defaultLook } from '../look'
import type { Look } from '../look'
import { defaultCharms2 } from './charms2'
import type { CharmPick } from './charms2'
import { defaultWeights2 } from './weights2'
import type { Weights2 } from './weights2'
import type { Move2, Poe2LootState, Vis2 } from './edits'
import { canTakeItems, homeStepIn, readSections, stepKey } from './sections'
import type { Section2, Step2 } from './sections'
import { matchItem2 } from './match'
import { settleDoc } from '../match'
import type { ItemFacts2 } from './match'
import type { MatchResult } from '../match'
import { LEVELS_COUNT } from './levels'
import { noAppHeader, noAppName } from '../noapp'
import { isClaimable } from '../../poe2/area-rules'
import { isMapArea } from '../../shared/map-areas'
import { LEVEL_NAMES, ladderTarget, levelForArea, pushArea } from '../strictness'
import { toast } from '../../ui/layer'
import { HISTORY2_DOC, HISTORY2_SIZE, changes2, emptyHistory2, normalizeHistory2, record2, snap2, snapAt } from './history2'
import type { CardUndoHost } from '../card-undo'
import type { History2, Snap2 } from './history2'
import { applyShared2 } from './share2'
import type { SharePart2, Shared2 } from './share2'
import { TIER_1_LEVEL, tierOfLevel } from './ladder2'
import { customSoundsIn, installPackSounds } from '../sounds'
import { startVis } from './league-start2'
import type { LeagueStart } from './league-start2'
import { normalizeSafety2 } from './safety2'
import type { Prices2, Safety2, Safety2Input } from './safety2'
import type { Lists2 } from './shadow/lists2'

const DAY = 24 * 60 * 60 * 1000

// One change the price check chip makes (verdict.ts Loot2Fix).
export type Edit2 =
  | { kind: 'move', type: string, base: string, to: string }
  | { kind: 'vis', step: Step2, vis: Vis2 }

const stem = (name: string) => name.replace(/\.filter$/i, '')

// PoE 1's reload settings, shared on the widget: chat reload on at all, and
// held outside town and hideout.
export interface ReloadPrefs { viaChat: boolean, whenSafe: boolean }

export function useLoot2 (state: () => Poe2LootState, prefs: () => ReloadPrefs = () => ({ viaChat: true, whenSafe: false }), build: () => BuildRuleInput | null = () => null, buildPending: () => boolean = () => false, start: () => LeagueStart | null = () => null, startOff: () => void = () => {}, prices: () => { lists: Lists2, prices: Prices2 } | null = () => null) {
  const loading = ref(false)
  const saving = ref(false)
  const error = ref<string | null>(null)
  // NeverSink's file at this strictness, parsed; and with your changes.
  const source = shallowRef<FilterDoc | null>(null)
  // Rules from the active PoB build go first, as in PoE 1 (the editor's
  // sections leave them out: they're set in PoB builds › Filter).
  const buildBlocks = computed(() => buildRuleBlocks2(build(), state().buildRules))
  const buildSig = computed(() => buildBlocks.value.length ? JSON.stringify([build(), state().buildRules]) : '')
  // League start mode (league-start2.ts): NeverSink's hidden currency steps
  // shown at your Strictness. Never saved as your edits.
  const leagueStart = computed(() => start())
  const fileLevel = () => state().ns.level
  const withStart = (vis: Poe2LootState['vis']) => source.value ? startVis(source.value, vis, leagueStart.value) : vis
  // Never hide value (safety2.ts): poe.ninja's prices and your line, when on.
  const net = computed<Safety2Input | null>(() => {
    const line = state().safety
    const p = line?.on ? prices() : null
    return p ? { ...p, line } : null
  })
  const doc = computed<FilterDoc | null>(() => {
    if (!source.value) return null
    // Settled so matchItem2 walks it by index: every price check chip,
    // preview row and Alt+F card matches against this doc.
    return settleDoc(applyEdits2(source.value, { ...state(), vis: withStart(state().vis) }, buildBlocks.value.map(b => ({ ...b })), net.value))
  })
  const namesSig = computed(() => source.value ? droppedNames(source.value) : '')
  const sections = computed<Section2[]>(() => doc.value ? readSections(doc.value) : [])
  const editsKey = computed(() => editsSig(state()))
  // What the safety net lists in the file, as PoE 1 counts it: new prices
  // that change the list leave the file unsaved ('' while off or empty).
  const netBases = computed(() => {
    const blocks = doc.value?.blocks.filter(b => b.type === SAFETY_RULE_TYPE) ?? []
    return blocks.map(b => [b.tier, b.conditions.find(c => c.key === 'BaseType')?.values ?? []] as const)
  })
  const netCount = computed(() => netBases.value.reduce((n, [, l]) => n + l.length, 0))
  const netSig = computed(() => netBases.value.length ? JSON.stringify(netBases.value) : '')
  const dirty = computed(() => editsKey.value !== state().savedSig || buildSig.value !== state().savedBuildSig || netSig.value !== (state().savedNetSig ?? ''))
  const changes = computed(() => editCount(state()))
  // Saved, but the game still has the old file loaded.
  const pendingReload = ref(false)
  // A new file the game doesn't list yet.
  const newFile = ref(false)
  // Strictness, style or version changed since the last save (not in `dirty`,
  // which is your own changes only).
  const nsUnsaved = ref(false)
  // The last zone's level (most NeverSink rules ask for one), from Client.txt.
  const areaLevel = ref<number | null>(null)
  // In town or a hideout, where a reload can't catch you mid-fight.
  const inSafeZone = ref<boolean | null>(null)
  // Area levels of the last few waystone maps, for strictness by tier.
  const recentMaps = shallowRef<number[]>([])
  // What the tier ladder would pick now, whether or not it's paused.
  const ladderPick = computed(() => recentMaps.value.length ? levelForArea(state().auto.ladder, Math.max(...recentMaps.value)) : null)
  // The area line is written while the loading screen is still up.
  const SWITCH_AFTER_LOAD_MS = 4000
  let switchTimer: ReturnType<typeof setTimeout> | undefined
  const stopLog = onGameLog((lines) => {
    for (const { ev } of lines) {
      if (ev?.kind !== 'area') continue
      // A claimable hideout is a waystone map run, not a safe hideout.
      const safe = /town|hideout/i.test(ev.areaId) && !isClaimable(ev.areaId)
      inSafeZone.value = safe
      if (!safe) {
        areaLevel.value = ev.areaLevel
        // Waystone maps only: the acts, trials and boss arenas run at their
        // own levels and never move the ladder.
        if (isMapArea(ev.areaId) && ev.areaLevel >= TIER_1_LEVEL) recentMaps.value = pushArea(recentMaps.value, ev.areaLevel)
      }
      clearTimeout(switchTimer)
      // As PoE 1: the ladder switches only in town or a hideout, never mid-map.
      if (safe) switchTimer = setTimeout(() => { if (inSafeZone.value === true) followLadder() }, SWITCH_AFTER_LOAD_MS)
    }
  })
  onUnmounted(() => {
    stopLog()
    clearTimeout(switchTimer)
    flushHistory().catch(() => {})
  })

  async function readLevel (level: number): Promise<string> {
    const ns = state().ns
    if (ns.version) {
      try {
        return (await hostRequest('ns2-read', { version: ns.version, style: ns.style, level })).text
      } catch {}
    }
    const got = await hostRequest('ns2-download', { style: ns.style, spare: true }, 120_000)
    ns.version = got.version
    // A spare copy older than a version we know of leaves that update on offer.
    if (!got.spare || !ns.latest || got.version.localeCompare(ns.latest, 'en', { numeric: true }) > 0) ns.latest = got.version
    // A spare copy (offline) may be old: look for a newer one on the next load.
    ns.checkedAt = got.spare ? null : Date.now()
    return (await hostRequest('ns2-read', { version: got.version, style: ns.style, level })).text
  }

  // What `source` was read for, so a press made during a load is never lost.
  const wantKey = () => `${state().ns.version ?? ''}|${state().ns.style}|${fileLevel()}`
  let loadedKey: string | null = null
  let running: Promise<void> | null = null

  // Loads until `source` matches what the state asks for: a level, style or
  // version changed during a load loads again once it's done.
  function load (): Promise<void> {
    if (running) return running
    running = (async () => {
      loading.value = true
      error.value = null
      try {
        for (let i = 0; i < 5 && loadedKey !== wantKey(); i++) {
          const level = fileLevel()
          const text = await readLevel(level)
          // ns.version may have just been set by a download: key after the read.
          const key = wantKey()
          if (fileLevel() !== level) continue
          source.value = parseFilter(text)
          loadedKey = key
        }
        checkLatest().catch(() => {})
      } catch (e) {
        error.value = `Couldn't get NeverSink's PoE 2 filter: ${e instanceof Error ? e.message : String(e)}`
      } finally {
        loading.value = false
        running = null
      }
    })()
    return running
  }

  // Once a day: is there a newer NeverSink?
  async function checkLatest (force = false): Promise<void> {
    const ns = state().ns
    if (!force && ns.checkedAt && Date.now() - ns.checkedAt < DAY) return
    const got = await hostRequest('ns2-latest', {})
    ns.latest = got.version
    ns.checkedAt = Date.now()
  }

  const updateWaiting = computed(() => {
    const ns = state().ns
    return !!ns.latest && !!ns.version && ns.latest !== ns.version
  })

  // True once the newer file is in. Half an update never sticks: the version
  // moves only after its file reads, so a save can't write the old file under
  // the new version's name, and a failed load puts the old version back.
  async function updateNeverSink (): Promise<boolean> {
    const ns = state().ns
    const prev = ns.version
    let got: { version: string }
    try {
      got = await hostRequest('ns2-download', { style: ns.style }, 120_000)
      ns.latest = got.version
      ns.checkedAt = Date.now()
      // Readable before it's ours.
      await hostRequest('ns2-read', { version: got.version, style: ns.style, level: fileLevel() })
    } catch (e) {
      error.value = `Couldn't download NeverSink's PoE 2 filter: ${e instanceof Error ? e.message : String(e)}`
      return false
    }
    ns.version = got.version
    await load()
    // Judged by what was read, not by `error` (shared: a save failing meanwhile
    // sets it too).
    if (loadedKey !== wantKey()) {
      const why = error.value ?? `Couldn't read NeverSink ${got.version}.`
      ns.version = prev
      // `source` back in step with the version it names.
      await load()
      error.value = why
      return false
    }
    nsUnsaved.value = true
    hostRequest('ns2-prune', { keep: 3 }).catch(() => {})
    return true
  }

  async function setStyle (style: string): Promise<void> {
    if (state().ns.style === style) return
    state().ns.style = style
    nsUnsaved.value = true
    // Each style is its own download.
    state().ns.version = null
    await load()
  }

  // A strictness press: load that level and, once a file is out, write it.
  async function setLevel (level: number, opts: { save?: boolean } = {}): Promise<void> {
    const to = Math.max(0, Math.min(LEVELS_COUNT - 1, level))
    if (to === state().ns.level && source.value && loadedKey === wantKey()) return
    state().ns.level = to
    nsUnsaved.value = true
    await load()
    // Only the level asked for, and only if a later press hasn't moved on.
    // Not while the active build is still being read: the file would go out
    // without its build rules.
    if (opts.save && !buildPending() && state().ns.level === to && loadedKey === wantKey() && state().savedSig != null && !error.value) await save()
  }

  // A save already running: this one waits for it, then saves (the NeverSink
  // update's own save, say, never lost to an editor Save mid-write).
  let saveRunning: Promise<unknown> | null = null
  async function saveAfterRunning (): Promise<{ created: boolean } | null> {
    for (let r = saveRunning; r; r = saveRunning) await r.catch(() => {})
    return await save()
  }

  function save (): Promise<{ created: boolean } | null> {
    // Mid-load (a strictness or NeverSink version on its way): `doc` is still
    // the old file, and would go out under the new header. Saved once it's in.
    if (running) return running.then(() => save())
    if (!doc.value || saving.value) return Promise.resolve(null)
    const run = saveNow()
    saveRunning = run
    return run.finally(() => { if (saveRunning === run) saveRunning = null })
  }

  async function saveNow (): Promise<{ created: boolean } | null> {
    saving.value = true
    error.value = null
    try {
      await loadFilterNames()
      const s = state()
      // What this file holds, taken before the write: a change made while it
      // runs stays unsaved.
      const sig = editsSig(s)
      const bsig = buildSig.value
      const netsig = netSig.value
      const nsig = namesSig.value
      const out = doc.value
      if (!out) throw new Error('NeverSink’s filter isn’t loaded.')
      // As PoE 1: the game refuses a whole filter over one bad line and keeps
      // the old one, so a rule of yours it can't read (a share code's map
      // icon colour, say) is named here instead of written.
      const problems = validateFilter(out)
      if (problems.length) throw new Error(`the game would reject it: ${describeProblem(problems[0])}${problems.length > 1 ? ` (and ${problems.length - 1} more)` : ''}`)
      // The Custom sounds style names NeverSink's sound files: the game looks
      // for them beside the filter (dir '' is the game's own filter folder).
      await installPackSounds(customSoundsIn(out), '').catch(() => {
        toast('Couldn\'t copy NeverSink\'s sounds into your filter folder, so those rules will be silent.')
      })
      const res = await hostRequest('filter-write', { name: s.output, text: serializeFilter(out, header2(s.ns)) })
      s.savedSig = sig
      s.savedBuildSig = bsig
      if (netsig || s.savedNetSig) s.savedNetSig = netsig
      if (nsig || s.savedNames) s.savedNames = nsig
      nsUnsaved.value = false
      if (res.created) newFile.value = true
      pendingReload.value = true
      return { created: res.created }
    } catch (e) {
      error.value = `Couldn't save the filter: ${e instanceof Error ? e.message : String(e)}`
      return null
    } finally {
      saving.value = false
    }
  }

  // The no-app copy (../noapp.ts): NeverSink one Strictness looser with your
  // changes and build rules, in its own file. PoE 2's filter holds no prices,
  // so nothing in it goes stale but NeverSink's own tiers.
  const exportingNoApp = ref(false)
  async function exportNoApp (pick?: number): Promise<{ name: string, level: number, created: boolean } | null> {
    // Mid-load, source may still be the level you left.
    if (!source.value || exportingNoApp.value || loading.value) return null
    exportingNoApp.value = true
    try {
      await loadFilterNames()
      const s = state()
      // Your own Strictness, without league start mode: the copy outlives it.
      const from = s.ns.level
      const level = Math.max(0, Math.min(pick ?? from, from))
      const base = level === fileLevel() ? source.value : parseFilter(await readLevel(level))
      const out = applyEdits2(base, s, buildBlocks.value.map(b => ({ ...b })))
      const name = noAppName(s.output)
      const at = Date.now()
      const head = noAppHeader({ at, league: null, level: LEVEL_NAMES[level], from: level !== from ? LEVEL_NAMES[from] : null, pricesAt: null })
      const problems = validateFilter(out)
      if (problems.length) throw new Error(`the game would reject it: ${describeProblem(problems[0])}`)
      await installPackSounds(customSoundsIn(out), '').catch(() => {})
      const res = await hostRequest('filter-write', { name, text: serializeFilter(out, head) })
      s.noApp = { name, at, level }
      // A new file: the game can't load it until its filter list is refreshed.
      return { name, level, created: res?.created === true }
    } catch (e) {
      error.value = `Couldn't save the offline copy: ${e instanceof Error ? e.message : String(e)}`
      return null
    } finally {
      exportingNoApp.value = false
    }
  }

  // Another filter file in the game, from a click (the no-app copy's Use it now).
  function useFilter (name: string): void {
    MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'paste-in-chat', text: `/itemfilter ${stem(name)}`, immediate: true } })
  }

  // After a save you asked for: reload now when your settings allow it, else
  // the dock's Reload now waits for a press.
  function reloadIfAllowed (): void {
    const p = prefs()
    if (!p.viaChat) return
    if (p.whenSafe && inSafeZone.value !== true) return
    reloadInGame()
  }

  // One chat command, only because you pressed something.
  function reloadInGame (): void {
    pendingReload.value = false
    newFile.value = false
    MainProcess.sendEvent({
      name: 'CLIENT->MAIN::user-action',
      payload: { action: 'paste-in-chat', text: `/itemfilter ${stem(state().output)}`, immediate: true }
    })
  }

  function visWith (step: Step2, vis: Vis2 | null): Poe2LootState['vis'] {
    const key = stepKey(step.type, step.tier)
    // NeverSink's answer as the file has it now: league start mode's shown
    // steps count as shown, so hiding one keeps your Hide.
    const nsVis = withStart({})[key] ?? source.value?.blocks.find(b => b.type === step.type && b.tier === step.tier && !b.disabled)?.visibility
    // Back to NeverSink's own answer: no change kept.
    const next = Object.fromEntries(Object.entries(state().vis).filter(([k]) => k !== key))
    if (vis != null && vis !== nsVis) next[key] = vis
    return next
  }

  function movesWith (type: string, base: string, to: string): Move2[] {
    const next = state().moves.filter(m => !(m.type === type && m.base === base))
    // Back where NeverSink had it: nothing to keep.
    const home = source.value ? homeStep(readSections(source.value), type, base) : null
    if (home?.tier !== to) next.push({ type, base, to })
    return next
  }

  function setVis (step: Step2, vis: Vis2 | null): void {
    state().vis = visWith(step, vis)
  }

  function moveItem (type: string, base: string, to: string): void {
    state().moves = movesWith(type, base, to)
  }

  // One change from the price check chip: what the item's visibility would be
  // with it, and making it with an undo that takes back only that change.
  function previewEdit (edit: Edit2, facts: ItemFacts2): string | null {
    if (!source.value) return null
    const s = state()
    const next = edit.kind === 'move'
      ? { vis: s.vis, moves: movesWith(edit.type, edit.base, edit.to), rules: s.rules, looks: s.looks, look: s.look, charms: s.charms, gearRanks: s.gearRanks, weights: s.weights }
      : { vis: visWith(edit.step, edit.vis), moves: s.moves, rules: s.rules, looks: s.looks, look: s.look, charms: s.charms, gearRanks: s.gearRanks, weights: s.weights }
    // Your rules and your build's go first here too: one of them may decide the item.
    const d = applyEdits2(source.value, { ...next, vis: withStart(next.vis) }, buildBlocks.value.map(b => ({ ...b })), net.value)
    return matchItem2(d, facts).visibility
  }

  function applyEdit (edit: Edit2): () => void {
    if (edit.kind === 'move') {
      const was = state().moves.find(m => m.type === edit.type && m.base === edit.base)
      moveItem(edit.type, edit.base, edit.to)
      return () => {
        const rest = state().moves.filter(m => !(m.type === edit.type && m.base === edit.base))
        state().moves = was ? [...rest, was] : rest
      }
    }
    const was = state().vis[edit.step.key] ?? null
    setVis(edit.step, edit.vis)
    return () => setVis(edit.step, was)
  }

  function undoMove (m: Move2): void {
    state().moves = state().moves.filter(x => x !== m)
  }

  // A file was written before: a save now replaces one the game already lists.
  const everSaved = computed(() => state().savedSig != null)

  function resetAll (): void {
    state().vis = {}
    state().moves = []
    state().rules = []
    state().looks = {}
    state().look = defaultLook()
    state().charms = defaultCharms2()
    state().gearRanks = {}
    state().weights = { ...defaultWeights2(), on: false }
  }

  // ---- gear ranks and weights ----

  // A base's rare rank (0: not ranked), or null for NeverSink's own.
  // The safety net's switch and line (safety2.ts).
  function setSafety (patch: Partial<Safety2>): void {
    state().safety = normalizeSafety2({ ...state().safety, ...patch })
  }

  function setGearRank (base: string, rank: number | null): void {
    const next = withoutKey(state().gearRanks, base)
    if (rank != null) next[base] = rank
    state().gearRanks = next
  }

  function setWeights (w: Weights2): void {
    state().weights = JSON.parse(JSON.stringify(w))
  }

  // ---- flasks and charms ----

  function setCharm (base: string, pick: CharmPick | null): void {
    const c = state().charms
    const bases = withoutKey(c.bases, base)
    if (pick) bases[base] = pick
    state().charms = { ...c, bases }
  }

  function setCharmQuality (quality: number | null): void {
    state().charms = { ...state().charms, quality }
  }

  // ---- looks ----

  // A step's look in NeverSink's file as it came (the Style editor's reset dots).
  function sourceLook (step: Step2): StylePatch | null {
    const blocks = source.value?.blocks.filter(b => b.type === step.type && b.tier === step.tier) ?? []
    const lead = blocks.find(b => !b.disabled) ?? blocks[0]
    return lead ? readStyle(lead.actions) : null
  }

  // A change from a step's Style editor, on top of what you set before.
  // Settings the same as NeverSink's aren't kept.
  function setStepLook (step: Step2, patch: StylePatch): void {
    const s = sourceLook(step) ?? {}
    // What the step has with no line of its own: the game's defaults (the
    // Style editor's reset dots send those).
    const src: Record<string, unknown> = { fontSize: DEFAULT_FONT, text: DEFAULT_TEXT, background: DEFAULT_BG, border: null, sound: null, effect: null, icon: null, ...s }
    const merged: StylePatch = { ...(state().looks[step.key] ?? {}), ...patch }
    const kept = clampPatch(Object.fromEntries(Object.entries(merged).filter(([k, v]) => JSON.stringify(v) !== JSON.stringify(src[k] ?? null))) as StylePatch)
    const next = withoutKey(state().looks, step.key)
    if (Object.keys(kept).length) next[step.key] = kept
    state().looks = next
  }

  function resetStepLook (key: string): void {
    state().looks = withoutKey(state().looks, key)
  }

  function setLook (look: Look): void {
    state().look = { ...look }
  }

  loadFilterNames().catch(() => {})
  // A patch can drop names the file in the game still has: it needs a save.
  watch(namesSig, (sig) => {
    if (sig && state().savedSig != null && sig !== (state().savedNames ?? '')) nsUnsaved.value = true
  })

  // League start mode turning on or off changes the file: read it again and,
  // when the game has one with nothing of yours unsaved, write it (the reload
  // waits for a press, as the tier ladder's).
  watch(() => leagueStart.value != null, (now, was) => {
    if (now === was) return
    // A Strictness, style or change of yours not saved yet stays unsaved.
    const mine = nsUnsaved.value || dirty.value
    nsUnsaved.value = true
    if (!source.value) return
    load().then(() => {
      if (!mine && state().savedSig != null && !buildPending() && !error.value) return save()
    }).catch(() => {})
  })

  // ---- strictness by waystone tier ----

  let heldFor: number | null = null
  // In town or a hideout after maps: switch to what the ladder says, and save.
  // The reload waits for a press (GGG's rules: a command only from a key or
  // click), so Reload now shows on the dock. Returns true when it switched.
  function followLadder (): boolean {
    const s = state()
    if (loading.value || saving.value || !source.value) return false
    const target = ladderTarget(s.auto, recentMaps.value)
    if (target == null || target === s.ns.level) return false
    // A switch saves, and you haven't said your changes are ready for the game.
    if (dirty.value && s.savedSig != null) {
      if (heldFor !== target) toast(`Strictness by tier wants ${LEVEL_NAMES[target]}, but waits until you save your changes.`)
      heldFor = target
      return false
    }
    heldFor = null
    const before = s.ns.level
    const tier = tierOfLevel(Math.max(...recentMaps.value))
    setLevel(target, { save: true }).then(() => {
      if (s.ns.level !== target) return
      toast(`Loot filter: ${LEVEL_NAMES[target]}, for tier ${tier} waystones.${pendingReload.value && !newFile.value ? ' Reload now to use it.' : ''}`, {
        undo: () => { s.auto.paused = true; setLevel(before, { save: true }).catch(() => {}) }
      })
    }).catch(() => {})
    return true
  }

  // A strictness press of yours: the ladder pauses until you resume it, or
  // pick what it would pick anyway.
  function pickByHand (level: number): void {
    const a = state().auto
    if (!a.on) return
    a.paused = ladderPick.value == null || ladderPick.value !== level
  }

  function resumeLadder (): void {
    state().auto.paused = false
    followLadder()
  }

  // ---- own rules ----

  function nextRuleId (): number {
    return state().rules.reduce((m, r) => Math.max(m, r.id), 0) + 1
  }

  // ---- history ----

  const history = shallowRef<History2>(emptyHistory2())
  let historyLoaded = false
  let historyReadOnly = false
  let historyTimer: ReturnType<typeof setTimeout> | undefined
  // Set while Undo or Redo writes the edits, so that isn't a new step.
  let replaying = false
  let lastSnap: Snap2 = snap2(state())

  async function flushHistory (): Promise<void> {
    clearTimeout(historyTimer)
    historyTimer = undefined
    if (!historyLoaded || historyReadOnly) return
    await hostRequest('doc-put', { ...HISTORY2_DOC, value: toRaw(history.value) })
  }

  function historyChanged (h: History2): void {
    history.value = h
    if (!historyLoaded || historyReadOnly) return
    clearTimeout(historyTimer)
    historyTimer = setTimeout(() => { flushHistory().catch(() => {}) }, 1000)
  }

  hostRequest('doc-get-strict', { ...HISTORY2_DOC }).then((file) => {
    // Steps made before the file was read go on top of it.
    const made = history.value
    const read = normalizeHistory2(file)
    const steps = [...read.steps, ...made.steps].slice(-HISTORY2_SIZE)
    history.value = made.steps.length ? { steps, at: steps.length - (made.steps.length - made.at) } : read
    historyLoaded = true
    if (made.steps.length) historyChanged(history.value)
  }).catch(() => {
    // There but unreadable (locked): work from memory this run, never overwrite it.
    historyReadOnly = true
    historyLoaded = true
  })

  // Every change to the edits, from any button, is a step.
  watch(() => editsSig(state()), () => {
    const now = snap2(state())
    if (!replaying) historyChanged(record2(history.value, lastSnap, now))
    lastSnap = now
  })

  function setEdits (snap: Snap2): void {
    replaying = true
    const s = state()
    s.vis = snap.vis
    s.moves = snap.moves
    s.rules = snap.rules
    s.looks = snap.looks ?? {}
    s.look = snap.look ?? defaultLook()
    s.charms = snap.charms ?? defaultCharms2()
    s.gearRanks = snap.gearRanks ?? {}
    s.weights = snap.weights ?? defaultWeights2()
    lastSnap = snap2(s)
    // The watcher runs before the next task: clear the flag after it.
    setTimeout(() => { replaying = false }, 0)
  }

  function goToStep (at: number): void {
    const h = history.value
    const to = Math.max(0, Math.min(h.steps.length, at))
    if (to === h.at) return
    const snap = snapAt(h, to)
    if (!snap) return
    setEdits(snap)
    historyChanged({ ...h, at: to })
  }

  const undoStep = () => goToStep(history.value.at - 1)

  // Alt+F's card Undo (card-undo.ts, PoE 1's): your edits as History keeps
  // them, put back as a step of their own, and named in History's words.
  const stepLabel = (key: string) => {
    const [type, tier] = key.split('|')
    const sec = sections.value.find(s => s.type === type)
    return `${sec?.name ?? type} › ${sec?.steps.find(s => s.tier === tier)?.name ?? tier}`
  }
  const cardUndoHost: CardUndoHost<Snap2> = {
    settleSteps: () => {},
    settingsNow: () => snap2(state()),
    timeline: editsKey,
    settingsRev: editsKey,
    restoreSettings: (to) => {
      const c = snap2(to)
      const s = state()
      s.vis = c.vis
      s.moves = c.moves
      s.rules = c.rules
      s.looks = c.looks ?? {}
      s.look = c.look ?? defaultLook()
      s.charms = c.charms ?? defaultCharms2()
      s.gearRanks = c.gearRanks ?? {}
      s.weights = c.weights ?? defaultWeights2()
    },
    describeChange: (a, b) => changes2(a, b, stepLabel).map(c => `${c.where}: ${c.what}`).join('; ') || 'Change'
  }
  const redoStep = () => goToStep(history.value.at + 1)

  // A share code's ticked parts in place of yours: one History step for the
  // edits. Returns an undo that also puts the tier ladder back.
  function importShared (c: Shared2, parts: ReadonlySet<SharePart2>): () => void {
    const s = state()
    const before = snap2(s)
    const auto = JSON.parse(JSON.stringify(s.auto))
    applyShared2(s, c, parts)
    const afterSig = editsSig(s)
    const stepped = afterSig !== editsSig(before)
    return () => {
      s.auto = auto
      // Only while the imported edits are still the ones in effect. By the
      // edits kept before, not the History position: a full History (50
      // steps) or a step merged with the one before moves that.
      if (!stepped || editsSig(s) !== afterSig) return
      const h = history.value
      const top = h.steps[h.at - 1]
      if (top && editsSig(top.before) === editsSig(before) && editsSig(top.after) === afterSig) undoStep()
      // Not History's own step: back to the kept edits, as a step of its own.
      else { s.vis = before.vis; s.moves = before.moves; s.rules = before.rules }
    }
  }

  // ---- other strictness levels (the Always on page) ----

  // NeverSink's file at another strictness, read once per version and style.
  const levelDocs = new Map<string, Promise<FilterDoc>>()
  function levelSource (level: number): Promise<FilterDoc> | null {
    const ns = state().ns
    if (!ns.version) return null
    const key = `${ns.version}|${ns.style}|${level}`
    let p = levelDocs.get(key)
    if (!p) {
      p = hostRequest('ns2-read', { version: ns.version, style: ns.style, level }).then(r => parseFilter(r.text))
      levelDocs.set(key, p)
      p.catch(() => levelDocs.delete(key))
    }
    return p
  }

  // A NeverSink file with your changes and build rules, as it would be written.
  function withMine (src: FilterDoc): FilterDoc {
    return applyEdits2(src, state(), buildBlocks.value.map(b => ({ ...b })))
  }

  function match (facts: ItemFacts2) {
    return doc.value ? matchItem2(doc.value, facts) : null
  }

  // The item at another strictness, as that level's file would be written
  // now: your changes, build rules and league start mode's shown steps (the
  // Alt+F card's By strictness grid). The level in use is the live match.
  async function levelMatch (level: number, facts: ItemFacts2): Promise<MatchResult | null> {
    if (level === state().ns.level) return match(facts)
    const src = levelSource(level)
    if (!src) return null
    try {
      const d = await src
      // With the safety net, as `doc` writes the level in use.
      return matchItem2(applyEdits2(d, { ...state(), vis: startVis(d, state().vis, leagueStart.value) }, buildBlocks.value.map(b => ({ ...b })), net.value), facts)
    } catch { return null }
  }

  return {
    leagueStart,
    leagueStartOff: startOff,
    exportNoApp,
    exportingNoApp,
    useFilter,
    loading,
    saving,
    error,
    source,
    doc,
    sections,
    dirty,
    changes,
    netCount,
    buildBlocks,
    pendingReload,
    newFile,
    areaLevel,
    updateWaiting,
    load,
    checkLatest,
    updateNeverSink,
    setStyle,
    setLevel,
    save,
    saveAfterRunning,
    reloadInGame,
    reloadIfAllowed,
    setVis,
    moveItem,
    undoMove,
    previewEdit,
    applyEdit,
    everSaved,
    nsUnsaved,
    editsKey,
    resetAll,
    sourceLook,
    setStepLook,
    resetStepLook,
    setLook,
    setCharm,
    setGearRank,
    setSafety,
    setWeights,
    levelSource,
    withMine,
    setCharmQuality,
    match,
    levelMatch,
    ladderPick,
    recentMaps,
    followLadder,
    pickByHand,
    resumeLadder,
    nextRuleId,
    history,
    goToStep,
    undoStep,
    cardUndoHost,
    redoStep,
    flushHistory,
    importShared
  }
}

export type Loot2Store = ReturnType<typeof useLoot2>

function withoutKey<T> (rec: Record<string, T>, key: string): Record<string, T> {
  return Object.fromEntries(Object.entries(rec).filter(([k]) => k !== key))
}

// The step that takes an item in its group: the first one listing it.
export function homeStep (sections: Section2[], type: string, base: string): Step2 | null {
  const sec = sections.find(s => s.type === type)
  return sec ? homeStepIn(sec, base) : null
}

// Items a step really takes: listed there and in no step above it.
export function stepItems (sec: Section2, step: Step2): string[] {
  const out: string[] = []
  for (const base of step.bases) {
    // Hidden catch-alls list everything: only what nothing above takes.
    if (homeStepIn(sec, base) === step) out.push(base)
  }
  return out
}

export { canTakeItems, homeStepIn }
