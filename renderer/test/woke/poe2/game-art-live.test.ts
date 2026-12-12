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
    // This app's manifest lacks Shroud's and Abyssus' pictures (a newer data download names them).
    const fetch0 = globalThis.fetch
    vi.stubGlobal('fetch', async (input: string, init?: RequestInit) => {
      const res = await fetch0(input, init)
      if (!String(input).endsWith('images/poe2-art/files.json')) return res
      const list = (await res.json() as string[]).filter(f => !/ShadowSmokeBombSkillGem|Abyssus/.test(f))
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

  it('falls through to learned art, then the base\'s, instead of a missing file', () => {
    expect(ITEM_BY_REF('GEM', 'Shroud')![0].icon).toBe(LEARNED)
    const abyssus = ITEM_BY_REF('UNIQUE', 'Abyssus')![0]
    const base = ITEM_BY_REF('ITEM', abyssus.unique!.base)![0].icon
    expect(abyssus).toMatchObject({ icon: base, artFromBase: true })
    // Pictures the app does ship still show.
    expect(ITEM_BY_REF('UNIQUE', 'Agnar')![0].icon).toMatch(/^\/images\/poe2-art\//)
  })
})
