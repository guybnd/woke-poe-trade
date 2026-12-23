// The build chip goes away with its item: only its own tooltip goes with it.
// The price check's warm-up samples closed the one you were reading elsewhere.
import { beforeAll, expect, it, vi } from 'vitest'
import { computed, createSSRApp, effectScope, reactive, ref, ssrContextKey } from 'vue'

const leaving = vi.hoisted(() => [] as Array<() => void>)
vi.mock('vue', async (original) => ({ ...await original<typeof import('vue')>(), onBeforeUnmount: (fn: () => void) => { leaving.push(fn) } }))
vi.mock('@/web/woke/pob-builds/active', () => ({
  useActiveBuild: () => ({
    details: ref(null), level: ref(90), act: ref(10), charName: ref(''), loadout: ref(undefined), className: ref('Templar'), relPath: ref('a.xml')
  })
}))
vi.mock('@/web/woke/personal', () => ({ personalSignedIn: computed(() => false) }))

/* eslint-disable import-x/first */
import BuildFitChip from '@/web/woke/pob-builds/BuildFitChip.vue'
import { tip } from '@/web/woke/ui/tooltip/tooltip'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
/* eslint-enable import-x/first */

beforeAll(loadGameData)

function chip () {
  leaving.length = 0
  const app = createSSRApp({ render: () => null }).provide(ssrContextKey, { modules: new Set() })
  const comp = BuildFitChip as unknown as { setup: (p: unknown, c: unknown) => Record<string, any> } // eslint-disable-line @typescript-eslint/no-explicit-any
  return app.runWithContext(() => effectScope(true).run(() => comp.setup(reactive({ item: parseItem(fixture('items/rare-ring.txt')) }), { expose () {}, emit () {}, slots: {}, attrs: {} }))!)
}
const other = { content: { kind: 'gem', name: 'Enlighten' }, anchor: {}, zoom: 1 } as unknown as typeof tip.value

it("leaves another window's tooltip up", () => {
  chip()
  tip.value = other
  leaving.forEach(fn => { fn() })
  expect(leaving.length).toBeGreaterThan(0)
  expect(tip.value).toBe(other)
})
it('takes its own down', () => {
  const state = chip()
  state.enter({ currentTarget: {} })
  tip.value = other
  leaving.forEach(fn => { fn() })
  expect(tip.value).toBeNull()
})
