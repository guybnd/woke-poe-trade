// Map mods data files (map mods polish, WOKEPOET-1098): a failed read says so
// and the next ask reads again, in PoE 1 (map-bonuses.json) and PoE 2
// (waystone-mods.json, expedition-mods.json). Before, the failed read stayed
// cached and the tab showed "Loading…" until the app restarted.
import { afterEach, describe, expect, it, vi } from 'vitest'

afterEach(() => { vi.unstubAllGlobals(); vi.resetModules() })

function fetchFailingOnce (body: unknown) {
  let calls = 0
  vi.stubGlobal('fetch', vi.fn(async () => {
    calls++
    return calls === 1
      ? new Response('', { status: 500 })
      : new Response(JSON.stringify(body), { status: 200 })
  }))
}

describe('a failed data file is read again on the next ask', () => {
  it('PoE 1: map-bonuses.json', async () => {
    fetchFailingOnce({ v: 1, mods: [] })
    const m = await import('@/web/woke/map-mods/bonuses')
    expect(await m.loadMapBonuses()).toBeNull()
    const failedShown = m.mapBonusFailed?.value
    // The next ask reads the file again.
    expect(await m.loadMapBonuses()).not.toBeNull()
    // The failure was flagged, so the tab offered Try again.
    expect(failedShown).toBe(true)
    expect(m.mapBonusData.value).not.toBeNull()
    expect(m.mapBonusFailed?.value).toBe(false)
  })

  it('PoE 2: waystone-mods.json', async () => {
    fetchFailingOnce({ v: 1, waystone: [], tablet: [] })
    const m = await import('@/web/woke/map-mods/poe2/state')
    expect(await m.loadWaystoneData()).toBeNull()
    const failedShown = m.waystoneFailed?.value
    // The next ask reads the file again.
    expect(await m.loadWaystoneData()).not.toBeNull()
    // The failure was flagged, so the tab offered Try again.
    expect(failedShown).toBe(true)
    expect(m.waystoneData.value).not.toBeNull()
    expect(m.waystoneFailed.value).toBe(false)
  })

  it('PoE 2: expedition-mods.json', async () => {
    fetchFailingOnce({ v: 1, mods: [] })
    const m = await import('@/web/woke/map-mods/poe2/expedition')
    expect(await m.loadExpeditionData()).toBeNull()
    const failedShown = m.expeditionFailed?.value
    // The next ask reads the file again.
    expect(await m.loadExpeditionData()).not.toBeNull()
    // The failure was flagged, so the tab offered Try again.
    expect(failedShown).toBe(true)
    expect(m.expeditionFailed.value).toBe(false)
  })
})
