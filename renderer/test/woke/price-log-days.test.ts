// The Prices tab's days by name, over midnight and the days the clocks change.
// The tab is the same in both games.
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { mountSetup, stubPage } from '../helpers/mount-setup'

// 2027 in Melbourne: 4 April is 25 hours long, 3 October 23.
process.env.TZ = 'Australia/Melbourne'
const at = (y: number, mo: number, d: number, h: number, m: number) => new Date(y, mo - 1, d, h, m).getTime()

describe('Prices tab, recent moves', () => {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any -- the component's own setup state
  let tab: any
  let now: { value: number }
  beforeAll(async () => {
    stubPage()
    const C = await import('@/web/Config')
    await import('@/web/background/Prices')
    C.updateConfig(C.defaultConfig())
    now = (await import('@/web/woke/ui/format')).nowMinute
    const PriceReviewTab = (await import('@/web/woke/loot-filter/PriceReviewTab.vue')).default
    const store = {
      moveLog: { daysOf: () => [], loadDay: async () => [], loadIndex: async () => {} },
      stepHold: ref(null),
      priceReview: ref([]),
      priceSoon: ref([]),
      prices: { breakdown: ref(new Map()) }
    }
    tab = mountSetup(PriceReviewTab, { store, config: { presets: { currency: {} }, safetyNet: {} } }).state
  }, 60_000)
  afterEach(() => { vi.useRealTimers() })
  const set = (t: number) => { vi.useFakeTimers({ toFake: ['Date'], now: t }); now.value = t }

  it('names yesterday by the calendar when the clocks change', () => {
    expect(new Date(2027, 3, 4).getTimezoneOffset()).not.toBe(new Date(2027, 3, 5).getTimezoneOffset())
    set(at(2027, 4, 4, 23, 30))
    expect([tab.dayLabel('2027-04-04'), tab.dayLabel('2027-04-03')]).toEqual(['Today', 'Yesterday'])
    set(at(2027, 10, 4, 0, 30))
    expect([tab.dayLabel('2027-10-04'), tab.dayLabel('2027-10-03'), tab.dayLabel('2027-10-02')]).toEqual(['Today', 'Yesterday', expect.stringMatching(/^Sat/)])
  })

  it('an open tab goes on to the new day at midnight', async () => {
    const { computed } = await import('vue')
    set(at(2027, 6, 10, 23, 59))
    const label = computed(() => tab.dayLabel('2027-06-10'))
    expect(label.value).toBe('Today')
    set(at(2027, 6, 11, 0, 0))
    expect(label.value).toBe('Yesterday')
  })
})
