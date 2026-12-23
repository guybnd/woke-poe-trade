// PoE 1 and PoE 2 settings kept apart in one saved config (PoB builds and the
// loot filter): with every field set, PoE 1 to PoE 2 and back loses nothing,
// in the config as it is saved.
import { describe, expect, it } from 'vitest'
import { reactive } from 'vue'
import { swapGameFields, swapPobGameFields } from '@/web/woke/pob-builds/game-fields'
import { freshLootFields, swapLootFilterGameFields, swapLootGameFields } from '@/web/woke/loot-filter/game-fields'
import type { Game } from '@/web/woke/game-profile'

// Written out here on purpose: a name dropped from the tool's own list would leak
// that setting from one game into the other.
const POB = [
  'buildsDir', 'pobExe', 'pinned', 'activeBuild', 'followChars', 'followOff', 'loadouts',
  'unlinkedSets', 'tradeFolders', 'buildOrder', 'sortBy', 'folders', 'folderOrder', 'closedFolders', 'myNotes'
]
const LOOT = [
  'folder', 'sourceName', 'sourceOnline', 'sourceTitle', 'saveMode', 'edits', 'lastVersion', 'fallbackAreaLevel',
  'buildRules', 'savedBuildSig', 'savedExtraSig', 'savedClusterSig', 'savedLootSig', 'savedDefaultsSig', 'savedUserSig', 'savedPricesAt', 'savedPricesLeague',
  'noApp', 'savedSourceHash', 'savedSettings', 'savedStepTs', 'savedLevel', 'priceTiers', 'safetyNet', 'history',
  'neversink', 'ownBase', 'ownBaseSavePending', 'strictAuto', 'rules', 'presets', 'healthDismissed', 'netDismissed',
  'ruleNav', 'timeline', 'noticesOff', 'noticesSeen', 'profiles', 'activeProfile', 'lastProfileId', 'lootFresh'
]

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Any = Record<string, any>
const TOOLS: Array<{ name: string, wmType: string, fields: readonly string[], swap: (w: Any, game: Game) => boolean, all: (w: Any[], game: Game) => boolean, fresh: Any }> = [
  {
    name: 'PoB builds',
    wmType: 'woke-pob-builds',
    fields: POB,
    swap: (w, game) => swapGameFields(w as never, game),
    all: (w, game) => swapPobGameFields(w as never, game),
    fresh: { buildsDir: '', pobExe: '', pinned: [], activeBuild: null, followChars: {}, followOff: [], loadouts: {} }
  },
  {
    name: 'Loot filter',
    wmType: 'woke-loot-filter',
    fields: LOOT,
    swap: (w, game) => swapLootGameFields(w as never, game),
    all: (w, game) => swapLootFilterGameFields(w as never, game),
    fresh: freshLootFields()
  }
]
const saved = (w: Any) => JSON.parse(JSON.stringify(w)) as Any
// A value of its own for each field, nested as the real ones are.
const valuesOf = (fields: readonly string[], game: string) => Object.fromEntries(fields.map((k, i) => [k, i % 3 === 0 ? `${game} ${k}` : i % 3 === 1 ? [{ game, k }] : { [k]: { game, on: true } }]))

describe.each(TOOLS)('$name settings per game', ({ wmType, fields, swap, all, fresh }) => {
  const shared = { wmType, wmId: 7, anchor: { pos: 'tl', x: 5, y: 12 }, hotkey: 'F7' }
  const poe1 = valuesOf(fields, 'poe1')
  const poe2 = valuesOf(fields, 'poe2')

  it('brings every field back, PoE 1 to PoE 2 to PoE 1', () => {
    const w: Any = reactive({ ...shared, ...structuredClone(poe1) })
    expect(swap(w, 'poe2')).toBe(true)
    // PoE 2's first start: only the fresh values, PoE 1's all aside.
    expect(saved(w)).toEqual({ ...shared, ...fresh, fieldsGame: 'poe2', byGame: { poe1 } })
    Object.assign(w, structuredClone(poe2))
    expect(swap(w, 'poe1')).toBe(true)
    expect(saved(w)).toEqual({ ...shared, ...poe1, byGame: { poe2 } })
    expect('fieldsGame' in w).toBe(false)
    expect(swap(w, 'poe2')).toBe(true)
    expect(saved(w)).toEqual({ ...shared, ...poe2, fieldsGame: 'poe2', byGame: { poe1 } })
    // The other game's copy is its own: changing it here leaves the kept one.
    const field = fields[1]
    w[field][0].k = 'changed'
    expect(saved(w).byGame.poe1[field]).toEqual(poe1[field])
  })

  it('never shares the fresh values between two widgets', () => {
    const a: Any = { ...shared }
    const b: Any = { ...shared }
    swap(a, 'poe2')
    for (const v of Object.values(a)) if (Array.isArray(v)) v.push('mine')
    swap(b, 'poe2')
    expect(saved(b)).toEqual({ ...shared, ...fresh, fieldsGame: 'poe2', byGame: { poe1: {} } })
  })

  it("leaves a config that never ran PoE 2, and other tools' widgets, alone", () => {
    const w: Any = { ...shared, ...poe1 }
    const other: Any = { ...shared, ...poe1, wmType: 'woke-campaign' }
    expect(all([w, other], 'poe1')).toBe(false)
    expect(w).toEqual({ ...shared, ...poe1 })
    expect(all([w, other], 'poe2')).toBe(true)
    expect(w.fieldsGame).toBe('poe2')
    expect(other).toEqual({ ...shared, ...poe1, wmType: 'woke-campaign' })
    expect(all([w, other], 'poe2')).toBe(false)
  })
})
