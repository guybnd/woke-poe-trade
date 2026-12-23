// The files the real filter store saves for a new profile, at every Strictness
// in both tunings and with Loot off, and what they do with items. The store's
// mocks have to be in the golden's own file.
import { expect } from 'vitest'
import { effectScope, reactive } from 'vue'
import { parseFilter, type FilterDoc } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { seedLootFilterWidget, type LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { settleDoc, type MatchResult } from '@/web/woke/loot-filter/match'
import { LEVEL_IDS } from '@/web/woke/loot-filter/strictness'
import { fakeHost, type FakeHost } from '../../../../renderer/test/helpers/filter-host'
import { saveJson, saveTexts, type TextCase } from './save'
import type { Game } from './setup'

const WAYS = [{ id: 'woke', tuning: 'woke' as const, loot: true }, { id: 'std', tuning: undefined, loot: true }, { id: 'loot off', tuning: undefined, loot: false }]
// What the Rust test builds from: the parts a filter is made of.
const KEEP = ['presets', 'rules', 'edits', 'buildRules', 'safetyNet', 'netDismissed', 'ownBase'] as const
// What loads in the background (PoE 2's names) is in before anything is saved.
const settled = () => new Promise(resolve => setTimeout(resolve, 100))

async function capture (use: (host: FakeHost) => void): Promise<TextCase[]> {
  const out: TextCase[] = []
  for (const way of WAYS) {
    // A new profile each: nothing held over from the one before.
    const host = fakeHost()
    use(host)
    const scope = effectScope()
    const config = reactive(seedLootFilterWidget(1)) as LootFilterWidget
    config.ownBase = true
    config.folder = 'C:/filters'
    config.presets.currency.tuning = way.tuning
    config.presets.currency.on = way.loot
    const store = scope.run(() => useLootFilter(() => config))!
    await store.load()
    await settled()
    expect(store.error.value).toBeNull()
    expect(await store.save()).toBe(true)
    for (const level of LEVEL_IDS.keys()) {
      if (config.neversink.level !== level) expect(await store.setLevel(level)).not.toBeNull()
      const text = host.writes.at(-1)!.text
      expect(parseFilter(text).strictness).toBe(LEVEL_IDS[level])
      out.push({ id: `${way.id} ${level}`, input: { level, config: JSON.parse(JSON.stringify(Object.fromEntries(KEEP.map(k => [k, config[k]])))) }, text })
    }
    scope.stop()
  }
  return out
}

// Each answer: what it does, the line of the rule that decides, and of the
// rules before it that might have.
export async function saveFresh<T> (game: Game, use: (host: FakeHost) => void, facts: T[], match: (doc: FilterDoc, item: T) => MatchResult) {
  const a = await capture(use)
  saveTexts(`compose-fresh-${game}`, a, await capture(use))
  saveJson(`drops-${game}`, () => ({
    facts,
    filters: a.filter(x => !x.id.startsWith('loot off')).map(x => {
      const doc = settleDoc(parseFilter(x.text))
      return { id: x.id, answers: facts.map(f => { const m = match(doc, f); return [m.visibility, m.final?.block.line ?? 0, m.uncertain.map(u => u.block.line)] }) }
    })
  }))
}
