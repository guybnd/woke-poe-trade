// PoE 2's loot filter: NeverSink's PoE 2 filter from GitHub at your strictness,
// your changes on top, written to "NeverSink 2 (woke).filter" in
// Documents\My Games\Path of Exile 2 (main picks the game's folder).
import { computed, onUnmounted, ref, shallowRef } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { hostRequest } from '../../shared/host'
import { onGameLog } from '../../shared/game-log'
import { parseFilter, serializeFilter } from '../parse'
import type { FilterDoc } from '../parse'
import { applyEdits2, editCount, editsSig, header2 } from './edits'
import type { Move2, Poe2LootState, Vis2 } from './edits'
import { readSections, stepKey } from './sections'
import type { Section2, Step2 } from './sections'
import { matchItem2 } from './match'
import type { ItemFacts2 } from './match'
import { LEVELS_COUNT } from './levels'

const DAY = 24 * 60 * 60 * 1000

const stem = (name: string) => name.replace(/\.filter$/i, '')

export function useLoot2 (state: () => Poe2LootState) {
  const loading = ref(false)
  const saving = ref(false)
  const error = ref<string | null>(null)
  // NeverSink's file at this strictness, parsed; and with your changes.
  const source = shallowRef<FilterDoc | null>(null)
  const doc = computed<FilterDoc | null>(() => source.value ? applyEdits2(source.value, state()) : null)
  const sections = computed<Section2[]>(() => doc.value ? readSections(doc.value) : [])
  const dirty = computed(() => editsSig(state()) !== state().savedSig)
  const changes = computed(() => editCount(state()))
  // Saved, but the game still has the old file loaded.
  const pendingReload = ref(false)
  // A new file the game doesn't list yet.
  const newFile = ref(false)
  // The last zone's level (most NeverSink rules ask for one), from Client.txt.
  const areaLevel = ref<number | null>(null)
  const stopLog = onGameLog((lines) => {
    for (const { ev } of lines) {
      if (ev?.kind === 'area' && !/town|hideout/i.test(ev.areaId)) areaLevel.value = ev.areaLevel
    }
  })
  onUnmounted(() => { stopLog() })

  async function readLevel (level: number): Promise<string> {
    const ns = state().ns
    if (ns.version) {
      try {
        return (await hostRequest('ns2-read', { version: ns.version, style: ns.style, level })).text
      } catch {}
    }
    const got = await hostRequest('ns2-download', { style: ns.style }, 120_000)
    ns.version = got.version
    ns.latest = got.version
    ns.checkedAt = Date.now()
    return (await hostRequest('ns2-read', { version: got.version, style: ns.style, level })).text
  }

  async function load (): Promise<void> {
    if (loading.value) return
    loading.value = true
    error.value = null
    try {
      source.value = parseFilter(await readLevel(state().ns.level))
      checkLatest().catch(() => {})
    } catch (e) {
      error.value = `Couldn't get NeverSink's PoE 2 filter: ${e instanceof Error ? e.message : String(e)}`
    } finally {
      loading.value = false
    }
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

  async function updateNeverSink (): Promise<void> {
    const ns = state().ns
    const got = await hostRequest('ns2-download', { style: ns.style }, 120_000)
    ns.version = got.version
    ns.latest = got.version
    ns.checkedAt = Date.now()
    hostRequest('ns2-prune', { keep: 3 }).catch(() => {})
    await load()
  }

  async function setStyle (style: string): Promise<void> {
    if (state().ns.style === style) return
    state().ns.style = style
    // Each style is its own download.
    state().ns.version = null
    await load()
  }

  // A strictness press: load that level and, once a file is out, write it.
  async function setLevel (level: number, opts: { save?: boolean } = {}): Promise<void> {
    const to = Math.max(0, Math.min(LEVELS_COUNT - 1, level))
    if (to === state().ns.level && source.value) return
    state().ns.level = to
    await load()
    if (opts.save && state().savedSig != null && !error.value) await save()
  }

  async function save (): Promise<{ created: boolean } | null> {
    if (!doc.value || saving.value) return null
    saving.value = true
    error.value = null
    try {
      const s = state()
      const res = await hostRequest('filter-write', { name: s.output, text: serializeFilter(doc.value, header2(s.ns)) })
      s.savedSig = editsSig(s)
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

  // One chat command, only because you pressed something.
  function reloadInGame (): void {
    pendingReload.value = false
    newFile.value = false
    MainProcess.sendEvent({
      name: 'CLIENT->MAIN::user-action',
      payload: { action: 'paste-in-chat', text: `/itemfilter ${stem(state().output)}`, immediate: true }
    })
  }

  function setVis (step: Step2, vis: Vis2 | null): void {
    const s = state()
    const key = stepKey(step.type, step.tier)
    const nsVis = source.value?.blocks.find(b => b.type === step.type && b.tier === step.tier && !b.disabled)?.visibility
    // Back to NeverSink's own answer: no change kept.
    if (vis == null || vis === nsVis) delete s.vis[key]
    else s.vis[key] = vis
  }

  function moveItem (type: string, base: string, to: string): void {
    const s = state()
    s.moves = s.moves.filter(m => !(m.type === type && m.base === base))
    // Back where NeverSink had it: nothing to keep.
    const home = source.value ? homeStep(readSections(source.value), type, base) : null
    if (home?.tier !== to) s.moves.push({ type, base, to })
  }

  function undoMove (m: Move2): void {
    state().moves = state().moves.filter(x => x !== m)
  }

  function resetAll (): void {
    state().vis = {}
    state().moves = []
  }

  function match (facts: ItemFacts2) {
    return doc.value ? matchItem2(doc.value, facts) : null
  }

  return {
    loading,
    saving,
    error,
    source,
    doc,
    sections,
    dirty,
    changes,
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
    reloadInGame,
    setVis,
    moveItem,
    undoMove,
    resetAll,
    match
  }
}

export type Loot2Store = ReturnType<typeof useLoot2>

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
    const home = homeStepIn(sec, base)
    if (home === step) out.push(base)
  }
  return out
}

export function homeStepIn (sec: Section2, base: string): Step2 | null {
  let best: Step2 | null = null
  let at = Infinity
  for (const st of sec.steps) {
    for (const b of st.blocks) {
      if (b.disabled || b.index >= at) continue
      if (b.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.includes(base))) {
        best = st
        at = b.index
      }
    }
  }
  return best
}
