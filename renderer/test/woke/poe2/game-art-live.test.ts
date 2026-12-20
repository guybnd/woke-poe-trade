// Item data downloaded while the app runs (live data) can be newer than the
// app: its localArt can name a picture this app doesn't ship. Such a line counts
// as having no art, so the art learned from listings and a unique's base art
// still apply (never a broken picture).
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { ITEM_BY_REF } from '@/assets/data'

const LEARNED = 'https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvR2Vtcy9OZXcvU2hhZG93U21va2VCb21iU2tpbGxHZW0iLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1dXQ/0123456789/ShadowSmokeBombSkillGem.png'

describe('PoE 2 local art the app does not ship', () => {
  beforeAll(async () => {
    // This app's manifest lacks Shroud's picture (a newer data download names it).
    const fetch0 = globalThis.fetch
    vi.stubGlobal('fetch', async (input: string, init?: RequestInit) => {
      const res = await fetch0(input, init)
      if (!String(input).endsWith('images/poe2-art/files.json')) return res
      const list = (await res.json() as string[]).filter(f => !/ShadowSmokeBombSkillGem/.test(f))
      return new Response(JSON.stringify(list), { status: 200 })
    })
    Data.useArtFallback((ns, name) => ns === 'GEM' && name === 'Shroud' ? LEARNED : undefined)
    Data.useGameData('poe2')
    await Data.init('en')
  })
  afterAll(() => {
    Data.useArtFallback(null)
    vi.unstubAllGlobals()
  })

  // (Abyssus and Agnar were the uniques here: since the 20 Dec art refresh every
  // unique with a game picture has its CDN url, and no unique ships local art.)
  it('falls through to learned art instead of a missing file', () => {
    expect(ITEM_BY_REF('GEM', 'Shroud')![0].icon).toBe(LEARNED)
    // Pictures the app does ship still show.
    expect(ITEM_BY_REF('ITEM', 'Runic Fork')![0].icon).toMatch(/^\/images\/poe2-art\//)
  })
})
