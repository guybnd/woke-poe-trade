// Review fixes on the PoE 2 Alt+F card and NeverSink's update by itself, on
// the real trimmed NeverSink PoE 2 filter (each level its own file, as the
// e2e seed makes them) against a fake host:
// - an update on its own saves but never reloads in game (no /itemfilter
//   typed into chat mid-map); your Update press still reloads
// - half an update never sticks: the version moves only once its file reads
// - a save already running: the update's save waits for it, never lost
// - "Your changes came along" only when there are some
// - the By strictness grid has league start mode on other levels too, and
//   waits for edits to settle
// - a key's Undo takes back only that key's own rule
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import { effectScope, reactive, ref, shallowRef } from 'vue'
import { useLoot2 } from '@/web/woke/loot-filter/poe2/store'
import { defaultPoe2Loot, editsSig } from '@/web/woke/loot-filter/poe2/edits'
import type { Poe2LootState } from '@/web/woke/loot-filter/poe2/edits'
import { nsNoticeFor, runNsUpdate } from '@/web/woke/loot-filter/poe2/ns-auto'
import { useLevelGrid2 } from '@/web/woke/loot-filter/poe2/level-grid2'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { undoItemRule2, withItemRule2 } from '@/web/woke/loot-filter/poe2/card2'
import { parseFilter } from '@/web/woke/loot-filter/parse'

const TEXT = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8')
const levelText = (l: number) => TEXT.replace(/^Show # %H(\d)/gm, (all, n: string) => l >= Number(n) ? `Hide # %H${n}` : all)
const REGAL = { ...itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', 'Regal Orb', '--------', 'Stack Size: 1/20'].join('\n'), null), areaLevel: 80 }

const host = vi.hoisted(() => ({
  calls: [] as Array<{ name: string, args: Record<string, unknown> }>,
  events: [] as Array<{ name: string, payload: { action?: string, text?: string } }>,
  latest: 'v2',
  downloadFails: false,
  latestFails: false,
  // An older copy the host answers a failed first download with.
  spare: null as string | null,
  unreadable: new Set<string>(),
  writes: [] as string[],
  writeGate: null as Promise<void> | null,
  writeFails: false,
  // Holds the nth read of a version until opened.
  readGate: null as { version: string, nth: number, wait: Promise<void> } | null,
  reads: {} as Record<string, number>,
  failAfter: null as { version: string, n: number } | null
}))

vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (name: string, args: Record<string, unknown>) => {
    host.calls.push({ name, args })
    switch (name) {
      case 'ns2-download':
        if (host.downloadFails && host.spare && args.spare) return { version: host.spare, spare: true }
        if (host.downloadFails) throw new Error('offline')
        return { version: host.latest }
      case 'ns2-latest':
        if (host.latestFails) throw new Error('offline')
        return { version: host.latest }
      case 'ns2-read':
        if (host.unreadable.has(String(args.version))) throw new Error('no such file')
        host.reads[String(args.version)] = (host.reads[String(args.version)] ?? 0) + 1
        if (host.failAfter && host.failAfter.version === args.version && host.reads[String(args.version)] > host.failAfter.n) throw new Error('gone')
        if (host.readGate && host.readGate.version === args.version && host.reads[String(args.version)] === host.readGate.nth) await host.readGate.wait
        return { text: levelText(Number(args.level)) }
      case 'filter-write':
        if (host.writeGate) await host.writeGate
        if (host.writeFails) throw new Error('disk full')
        host.writes.push(String(args.text))
        return { path: 'x', created: false }
      default: return null
    }
  }
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent (e: { name: string, payload: { action?: string, text?: string } }) { host.events.push(e) }, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/ui/layer', () => ({ toast () {} }))
vi.mock('@/web/woke/loot-filter/sounds', async (orig) => ({
  ...(await orig<typeof import('@/web/woke/loot-filter/sounds')>()),
  installPackSounds: async () => 0
}))

const tick = () => new Promise(resolve => setTimeout(resolve, 0))
const pastes = () => host.events.filter(e => e.payload?.action === 'paste-in-chat' && /^\/itemfilter /.test(e.payload.text ?? ''))

// A filter saved once at v1, nothing unsaved.
async function savedStore (edit?: (s: Poe2LootState) => void, start: () => { cap: number, until: number } | null = () => null) {
  const state = reactive(defaultPoe2Loot()) as Poe2LootState
  state.ns.version = 'v1'
  state.ns.latest = 'v2'
  state.ns.checkedAt = Date.now()
  state.ns.level = 1
  edit?.(state)
  state.savedSig = editsSig(state)
  state.savedBuildSig = ''
  const store = useLoot2(() => state, () => ({ viaChat: true, whenSafe: false }), () => null, () => false, start)
  await store.load()
  return { state, store }
}

beforeEach(() => {
  host.calls = []
  host.events = []
  host.latest = 'v2'
  host.downloadFails = false
  host.latestFails = false
  host.spare = null
  host.unreadable = new Set()
  host.writes = []
  host.writeGate = null
  host.writeFails = false
  host.readGate = null
  host.reads = {}
  host.failAfter = null
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})
afterEach(() => { vi.useRealTimers() })

describe('NeverSink PoE 2 update by itself', () => {
  it('saves on its own but never reloads in game; your Update press does', async () => {
    const { state, store } = await savedStore()
    const got = await runNsUpdate(store, () => state, true)
    expect(got).toMatchObject({ kind: 'saved', from: 'v1', to: 'v2' })
    expect(host.writes).toHaveLength(1)
    expect(host.writes[0]).toContain('PoE 2 filter v2.')
    expect(pastes()).toEqual([])
    // The dock's Reload waits for you.
    expect(store.pendingReload.value).toBe(true)

    host.latest = 'v3'
    await store.checkLatest(true)
    await runNsUpdate(store, () => state, false)
    expect(pastes()).toHaveLength(1)
  })

  it('never takes half an update: a newer file that won\'t read leaves the old version', async () => {
    const { state, store } = await savedStore()
    host.unreadable.add('v2')
    expect(await store.updateNeverSink()).toBe(false)
    expect(state.ns.version).toBe('v1')
    expect(store.nsUnsaved.value).toBe(false)
    expect(store.error.value).toMatch(/no such file/)
    // Still waiting, so the dock can ask with the reason.
    expect(store.updateWaiting.value).toBe(true)
    const got = await runNsUpdate(store, () => state, true)
    expect(got).toMatchObject({ kind: 'failed' })
    expect(host.writes).toEqual([])
  })

  it('a save failing mid-update does not undo the update; a real failure puts the old file back', async () => {
    const { state, store } = await savedStore()
    let open!: () => void
    // The update's load (its 2nd read of v2) held while something else fails.
    host.readGate = { version: 'v2', nth: 2, wait: new Promise(resolve => { open = resolve }) }
    const update = store.updateNeverSink()
    for (let i = 0; i < 5 && store.loading.value !== true; i++) await tick()
    expect(store.loading.value).toBe(true)
    store.error.value = 'Could not save the filter: disk full'
    open()
    expect(await update).toBe(true)
    expect(state.ns.version).toBe('v2')

    // v3 downloads and reads once, then won't load: back to v2, its file
    // still the one loaded.
    host.latest = 'v3'
    host.readGate = null
    host.failAfter = { version: 'v3', n: 1 }
    expect(await store.updateNeverSink()).toBe(false)
    expect(state.ns.version).toBe('v2')
    expect(store.error.value).toMatch(/gone/)
    expect(store.loading.value).toBe(false)
    expect(store.doc.value).not.toBeNull()
    expect(store.match(REGAL)?.visibility).toBe('Show')
  })

  it('a save pressed mid-load waits for the new file, never the old one under the new header', async () => {
    const { state, store } = await savedStore()
    let open!: () => void
    host.readGate = { version: 'v2', nth: 2, wait: new Promise(resolve => { open = resolve }) }
    const update = store.updateNeverSink()
    for (let i = 0; i < 5 && store.loading.value !== true; i++) await tick()
    const saved = store.save()
    await tick()
    expect(host.writes).toEqual([])
    open()
    await update
    expect(await saved).not.toBeNull()
    expect(host.writes).toHaveLength(1)
    expect(host.writes[0]).toContain('PoE 2 filter v2.')
    expect(state.ns.version).toBe('v2')
  })

  it('a failed save after the download still shows the dock notice, with why', async () => {
    const { state, store } = await savedStore()
    host.writeFails = true
    const got = await runNsUpdate(store, () => state, true)
    expect(got).toMatchObject({ kind: 'failed' })
    const reason = got.kind === 'failed' ? got.reason : ''
    expect(reason).toMatch(/disk full/)
    // The version has moved: nothing is "waiting" any more.
    expect(state.ns.version).toBe('v2')
    expect(store.updateWaiting.value).toBe(false)
    const notice = nsNoticeFor({ updateWaiting: store.updateWaiting.value, saved: true, latest: state.ns.latest, version: state.ns.version, buildPending: false, unsaved: true, failed: { version: 'v2', reason }, seen: undefined })
    expect(notice).toMatchObject({ version: 'v2', failed: true })
    expect(notice?.text).toMatch(/v2 is in, but your filter wasn't saved with it: .*disk full/)
    // Not now hides it; another version's failure doesn't count.
    expect(nsNoticeFor({ updateWaiting: false, saved: true, latest: 'v2', version: 'v2', buildPending: false, unsaved: true, failed: { version: 'v2', reason }, seen: 'v2' })).toBeNull()
    expect(nsNoticeFor({ updateWaiting: false, saved: true, latest: 'v2', version: 'v2', buildPending: false, unsaved: true, failed: { version: 'v1', reason }, seen: undefined })).toBeNull()
  })

  it('waits for a save already running, then saves the update', async () => {
    const { state, store } = await savedStore()
    let open!: () => void
    host.writeGate = new Promise(resolve => { open = resolve })
    // A Save pressed in the editor, still writing.
    const manual = store.save()
    await tick()
    expect(store.saving.value).toBe(true)
    const auto = runNsUpdate(store, () => state, true)
    await tick()
    await tick()
    host.writeGate = null
    open()
    await manual
    const got = await auto
    expect(got).toMatchObject({ kind: 'saved', to: 'v2' })
    expect(host.writes).toHaveLength(2)
    expect(host.writes[1]).toContain('PoE 2 filter v2.')
    expect(store.dirty.value).toBe(false)
    expect(store.nsUnsaved.value).toBe(false)
  })

  it('says your changes came along only when you have some', async () => {
    const none = await savedStore()
    expect(await runNsUpdate(none.store, () => none.state, true)).toMatchObject({ kind: 'saved', carried: false })
    const some = await savedStore(s => { s.vis = { 'currency|t2': 'Hide' } })
    expect(await runNsUpdate(some.store, () => some.state, true)).toMatchObject({ kind: 'saved', carried: true })
  })

  it('a first download that fails takes the host\'s older copy, and the next check still offers the newer one', async () => {
    host.downloadFails = true
    host.spare = 'v0'
    const { state, store } = await savedStore(s => { s.ns.version = null; s.ns.latest = null })
    await tick()
    expect(store.error.value).toBeNull()
    expect(store.doc.value).not.toBeNull()
    expect(state.ns.version).toBe('v0')
    // GitHub answers again: not held off for a day.
    expect(state.ns.latest).toBe('v2')
    expect(store.updateWaiting.value).toBe(true)
  })

  it('another style picked offline takes an older copy, and the version you had stays on offer', async () => {
    const { state, store } = await savedStore()
    state.ns.latest = 'v1'
    host.downloadFails = true
    host.spare = 'v0'
    // GitHub's version check fails too.
    host.latestFails = true
    await store.setStyle('ZEN')
    expect(state.ns.version).toBe('v0')
    expect(state.ns.latest).toBe('v1')
    expect(store.updateWaiting.value).toBe(true)
  })

  it('gives the download\'s reason when it fails', async () => {
    const { state, store } = await savedStore()
    host.downloadFails = true
    host.spare = 'v0'
    const got = await runNsUpdate(store, () => state, true)
    expect(got.kind).toBe('failed')
    expect(got.kind === 'failed' && got.reason).toMatch(/offline/)
  })
})

describe('By strictness grid', () => {
  it('has league start mode on other levels too', async () => {
    const { state, store } = await savedStore(undefined, () => ({ cap: 6, until: Date.now() + 86_400_000 }))
    // Uber strict hides Regal Orb in NeverSink's own file.
    expect((await store.levelMatch(5, REGAL))?.visibility).toBe('Show')
    // The old grid read the file with your changes only: hidden there.
    expect(matchItem2(store.withMine(parseFilter(levelText(5))), REGAL).visibility).toBe('Hide')
    // What the file would be at that level: switch to it, same answer.
    state.ns.level = 5
    await store.load()
    expect(store.match(REGAL)?.visibility).toBe('Show')
  })

  it('without league start, other levels read as NeverSink has them', async () => {
    const { store } = await savedStore()
    expect((await store.levelMatch(5, REGAL))?.visibility).toBe('Hide')
    expect((await store.levelMatch(4, REGAL))?.visibility).toBe('Show')
  })

  it('reads once an item opens, and once per burst of edits', async () => {
    vi.useFakeTimers()
    const reads: number[] = []
    const editsKey = ref('a')
    const store = {
      doc: shallowRef({ blocks: [] }),
      editsKey,
      leagueStart: ref(null),
      levelMatch: async (l: number) => { reads.push(l); return null }
    }
    const state = reactive(defaultPoe2Loot()) as Poe2LootState
    state.ns.version = 'v1'
    const scope = effectScope()
    scope.run(() => useLevelGrid2(store as never, () => state, () => REGAL, () => true, 300))
    await vi.advanceTimersByTimeAsync(0)
    expect(reads).toHaveLength(7)
    for (const k of ['b', 'c', 'd', 'e', 'f']) {
      editsKey.value = k
      await vi.advanceTimersByTimeAsync(50)
    }
    expect(reads).toHaveLength(7)
    await vi.advanceTimersByTimeAsync(300)
    expect(reads).toHaveLength(14)
    scope.stop()
  })
})

describe('a key\'s toast Undo', () => {
  const facts = { itemClass: 'Stackable Currency', rarity: 'Normal' as const }
  it('takes back only its own rule, after other changes', () => {
    const first = withItemRule2([], 1, facts, 'Regal Orb', 'Hide', {})
    // Another rule made after it, by hand.
    const rules = [{ id: 7, name: 'Mine', on: true, conditions: [], visibility: 'Show' as const, patch: {} }, ...first.rules]
    expect(undoItemRule2(rules, first.id, null).map(r => r.id)).toEqual([7])
  })
  it('puts a rule an earlier key made back as it was', () => {
    const made = withItemRule2([], 1, facts, 'Regal Orb', 'Show', { fontSize: 45 })
    const was = made.rules[0]
    const hid = withItemRule2(made.rules, 2, facts, 'Regal Orb', 'Hide', {})
    expect(hid.id).toBe(1)
    expect(undoItemRule2(hid.rules, 1, was)).toEqual([was])
  })
  it('leaves a rule you deleted since deleted', () => {
    const made = withItemRule2([], 1, facts, 'Regal Orb', 'Hide', {})
    expect(undoItemRule2([], made.id, null)).toEqual([])
  })
})
