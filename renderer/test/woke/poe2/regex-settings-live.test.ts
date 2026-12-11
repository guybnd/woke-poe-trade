// Settings making PoE 2's Regex library list (settings/live-list.ts): it is
// made on the live widget and copied into Settings' copy and its last
// committed snapshot, so committing twice keeps live's starters and adds no
// duplicates (merge-live.ts as on master).
import { describe, it, expect, afterEach } from 'vitest'
import { reactive } from 'vue'
import { mergeConfigs } from '@/web/woke/settings/merge-live'
import { adoptLiveList, keepAdopted, onBasePatch } from '@/web/woke/settings/live-list'
import { gameList, gameListRead } from '@/web/woke/regex-library/game-list'
import { POE2_STARTERS, addPoe2Starters } from '@/web/woke/regex-library/poe2/starters'
import { emptyEntry, starterEntries } from '@/web/woke/regex-library/widget'
import type { RegexLibraryWidget } from '@/web/woke/regex-library/widget'
import { gameList as tradeList } from '@/web/woke/trade-searches/game-list'
import type { TradeSearchesWidget } from '@/web/woke/trade-searches/widget'
import type { Config } from '@/web/Config'

const lib = (): RegexLibraryWidget => ({ wmId: 3, wmType: 'woke-regex-library', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], anchor: { pos: 'cc', x: 50, y: 50 }, enableHotkeys: true, entries: starterEntries() } as RegexLibraryWidget)

// SettingsShell in small: a copy, the snapshot last committed, commit = merge into live.
function settings (live: Config) {
  const s = { copy: reactive(JSON.parse(JSON.stringify(live))) as Config, last: '' }
  s.last = JSON.stringify(s.copy)
  const adopted = new Set<string>()
  onBasePatch((wmId, key, value) => {
    adopted.add(`${wmId}\n${key}`)
    const base = JSON.parse(s.last) as Config
    const w = base.widgets.find(w => w.wmId === wmId) as unknown as Record<string, unknown>
    w[key] = value
    s.last = JSON.stringify(base)
  })
  return {
    ...s,
    get copy () { return s.copy },
    // Nothing to commit when the copy equals the snapshot.
    commit (): Config {
      const snap = JSON.stringify(s.copy)
      if (snap === s.last) return live
      const merged = mergeConfigs(JSON.parse(snap) as Config, JSON.parse(s.last) as Config, live)
      s.last = snap
      live.widgets = merged.widgets
      return live
    },
    snapshotSame: () => JSON.stringify(s.copy) === s.last,
    snap: () => JSON.stringify(s.copy),
    // The "Change saved" toast's Undo (SettingsShell restore()).
    restore (snap: string): void {
      const since = s.last
      const restored = JSON.parse(snap) as Config
      keepAdopted(restored, JSON.parse(since) as Config, adopted)
      s.copy = reactive(restored) as Config
      s.last = JSON.stringify(restored)
      live.widgets = mergeConfigs(JSON.parse(s.last) as Config, JSON.parse(since) as Config, live).widgets
    }
  }
}

afterEach(() => { onBasePatch(null) })

describe('Settings and PoE 2\'s list', () => {
  it('made from Settings on the live widget: add, commit twice; live keeps its starters, no duplicates', () => {
    // PoE 2, library window off: no list anywhere yet.
    const live = { widgets: [lib()] } as unknown as Config
    const st = settings(live)
    const copyLib = st.copy.widgets[0] as unknown as RegexLibraryWidget
    expect(gameListRead(copyLib, true).entries).toEqual([])
    // Settings needs the list: made on live (with its starters), copied in.
    const liveLib = live.widgets[0] as unknown as RegexLibraryWidget
    addPoe2Starters(gameList(liveLib, true, live.widgets))
    expect(adoptLiveList(copyLib, l => gameList(l, true, live.widgets), live.widgets as never)).toBe(true)
    expect(st.snapshotSame()).toBe(true)
    expect(adoptLiveList(copyLib, l => gameList(l, true, live.widgets), live.widgets as never)).toBe(false)
    // Add in Settings, commit.
    const list = gameList(copyLib, true)
    list.entries.push({ ...emptyEntry(list.entries), name: 'Mine', text: '"kalguur"' })
    st.commit()
    // A second change in Settings, commit again.
    gameList(copyLib, true).entries.push({ ...emptyEntry(gameList(copyLib, true).entries), name: 'Mine 2', text: '"rune of"' })
    st.commit()
    const out = (live.widgets[0] as unknown as RegexLibraryWidget).poe2!
    const names = out.entries.map(e => e.name)
    for (const s of POE2_STARTERS) expect(names).toContain(s.name)
    expect(names).toContain('Mine')
    expect(names).toContain('Mine 2')
    expect(out.starters).toBe(true)
    expect(new Set(out.entries.map(e => e.id)).size).toBe(out.entries.length)
    expect(new Set(names).size).toBe(names.length)
    // PoE 1's list is untouched.
    expect((live.widgets[0] as unknown as RegexLibraryWidget).entries.map(e => e.name)).toEqual(starterEntries().map(e => e.name))
  })

  it('Undo of a change saved before the list was made keeps live\'s list', () => {
    const live = { widgets: [lib()] } as unknown as Config
    const st = settings(live)
    // A change in Settings, saved: its toast's Undo goes back to before it.
    const before = st.snap()
    ;(st.copy.widgets[0] as unknown as RegexLibraryWidget).enableHotkeys = false
    st.commit()
    // Then the PoE 2 list is made on live and taken over.
    const liveLib = () => live.widgets[0] as unknown as RegexLibraryWidget
    addPoe2Starters(gameList(liveLib(), true, live.widgets))
    adoptLiveList(st.copy.widgets[0] as unknown as RegexLibraryWidget, l => gameList(l, true, live.widgets), live.widgets as never)
    // Undo the earlier change.
    st.restore(before)
    expect(liveLib().enableHotkeys).toBe(true)
    expect(liveLib().poe2?.entries.map(e => e.name)).toEqual(POE2_STARTERS.map(e => e.name))
    expect(gameListRead(st.copy.widgets[0] as unknown as RegexLibraryWidget, true).entries).toHaveLength(POE2_STARTERS.length)
  })

  it('a list the live window already made is copied as it is', () => {
    const live = { widgets: [lib()] } as unknown as Config
    const liveLib = live.widgets[0] as unknown as RegexLibraryWidget
    addPoe2Starters(gameList(liveLib, true, live.widgets))
    const st = settings(live)
    const copyLib = st.copy.widgets[0] as unknown as RegexLibraryWidget
    expect(adoptLiveList(copyLib, l => gameList(l, true, live.widgets), live.widgets as never)).toBe(false)
    expect(gameListRead(copyLib, true).entries).toHaveLength(POE2_STARTERS.length)
  })

  it('Trade searches the same way', () => {
    const live = { widgets: [{ wmId: 5, wmType: 'woke-trade-searches', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], entries: [] }] } as unknown as Config
    const st = settings(live)
    const copyW = st.copy.widgets[0] as unknown as TradeSearchesWidget
    expect(adoptLiveList(copyW, l => tradeList(l, true), live.widgets as never)).toBe(true)
    expect(st.snapshotSame()).toBe(true)
    expect((live.widgets[0] as unknown as TradeSearchesWidget).poe2).toEqual({ entries: [] })
  })
})
