// A search asked for while Search is switched off doesn't wait for it.
import { it, expect, vi } from 'vitest'
import { nextTick } from 'vue'
import { EARLY_PRESS_MS, searchRequest } from '@/web/woke/search/widget'

it('a search request nobody takes lapses, a newer one keeps its own time', async () => {
  vi.useFakeTimers()
  searchRequest.value = { query: 'mageblood' }
  await nextTick()
  vi.advanceTimersByTime(EARLY_PRESS_MS - 100)
  expect(searchRequest.value).toEqual({ query: 'mageblood' })
  searchRequest.value = { query: 'divine' }
  await nextTick()
  vi.advanceTimersByTime(200)
  expect(searchRequest.value).toEqual({ query: 'divine' })
  vi.advanceTimersByTime(EARLY_PRESS_MS)
  expect(searchRequest.value).toBeNull()
  vi.useRealTimers()
})

it('where the native app draws Search, the request goes to the app at once', async () => {
  const told: object[] = []
  Object.assign(globalThis, { window: globalThis, wokeNative: ['woke-search'], wokeTell: (what: object) => { told.push(what) } })
  searchRequest.value = { query: 'mageblood' }
  await nextTick()
  searchRequest.value = { query: 'm', typed: true }
  await nextTick()
  expect(told).toEqual([{ search: 'mageblood', typed: false }, { search: 'm', typed: true }])
  expect(searchRequest.value).toBeNull()
})
