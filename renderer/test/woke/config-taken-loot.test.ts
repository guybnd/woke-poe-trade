// A config from another page lands in the loot filter's widget in place: it is
// not a change of yours. No undo step, and an open Alt+F card starts over.
import { describe, it, expect, vi, beforeAll, beforeEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { useCardUndo } from '@/web/woke/loot-filter/card-undo'
import { applyConfig, configTaken } from '@/web/woke/shared/apply-config'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({
  MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) },
  Host: {}
}))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => ({ lookup: shallowRef(null), lootLookup: shallowRef(null), safety: shallowRef(null), currentLeague: shallowRef('Test'), updatedAt: shallowRef(null), wantPrices () {} }) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast () {} }))

beforeAll(loadGameData)
beforeEach(() => { sent.host = fakeHost() })

const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms))

// The settings and the store are the same in both games; PoE 2 has them for its own filter.
for (const game of ['poe1', 'poe2'] as const) {
  describe(`${game}: a config taken in`, () => {
    async function open () {
      const w = { wmId: 1, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
      initLootFilterWidget(w)
      if (game === 'poe2') (w as { fieldsGame?: string }).fieldsGame = 'poe2'
      const live = reactive({ widgets: [w] })
      const config = live.widgets[0] as LootFilterWidget
      const scope = effectScope()
      const { store, card } = scope.run(() => {
        const store = useLootFilter(() => config)
        return { store, card: useCardUndo(store, () => [config, configTaken.value]) }
      })!
      await store.load()
      await wait(600)
      return { live, config, store, card, stop: () => { scope.stop() } }
    }

    it('makes no undo step; the next change is one, on top of what came in', async () => {
      const { live, config, store, stop } = await open()
      const before = store.timeline.value.steps.length
      const next = copy(live)
      ;(next.widgets[0] as LootFilterWidget).presets.volume.percent = 77
      applyConfig(live, next)
      await wait(700)
      expect(config.presets.volume.percent).toBe(77)
      expect(store.timeline.value.steps.length).toBe(before)
      config.presets.volume.percent = 55
      await wait(700)
      expect(store.timeline.value.steps.length).toBe(before + 1)
      stop()
    })

    it("an open card's Undo doesn't write over it", async () => {
      const { live, config, card, stop } = await open()
      config.presets.volume.percent = 55
      await wait(700)
      expect(card.canUndo.value).toBe(true)
      const next = copy(live)
      ;(next.widgets[0] as LootFilterWidget).presets.volume.percent = 77
      applyConfig(live, next)
      await nextTick()
      expect(card.canUndo.value).toBe(false)
      card.undo()
      expect(config.presets.volume.percent).toBe(77)
      stop()
    })
  })
}
