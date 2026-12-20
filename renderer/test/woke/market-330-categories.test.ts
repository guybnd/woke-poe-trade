// The Market's poe.ninja categories for 3.30 (Covens): Threads replaced
// Scarabs, and Scrying Orbs, Forbidden jewels, Shrine belts,
// Incursion temples and flask bases are poe.ninja pages of their own
// (categories seen in the Covens dense overview, 2026-12-20).
import { afterEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))

/* eslint-disable import-x/first */
import { isListedType, overviewKind, slugForType, typeForSlug } from '@/web/woke/market/types'
import { EXCHANGE_TYPES, readVolumes, resetVolumeCache } from '@/web/woke/market/map-feed'
import { CATEGORY_GROUPS } from '@/web/woke/market/browser'
/* eslint-enable import-x/first */

const NEW_330: Array<[string, string]> = [
  ['Thread', 'threads'], ['ScryingOrb', 'scrying-orbs'], ['ForbiddenJewel', 'forbidden-jewels'],
  ['ShrineBelt', 'shrine-belts'], ['IncursionTemple', 'incursion-temples'], ['Flask', 'flasks']
]

afterEach(() => { Data.useGameData('poe1'); resetVolumeCache() })

describe('3.30 categories', () => {
  it('are listed, with their poe.ninja page slugs both ways', () => {
    for (const [type, slug] of NEW_330) {
      expect(isListedType(type)).toBe(true)
      expect(overviewKind(type, () => 10)).toBe('listed')
      expect(slugForType(type)).toBe(slug)
      expect(typeForSlug(slug)).toBe(type)
    }
    // Wombgift (15 rows) stays unlisted, its slug by the pattern: a listed
    // 'wombgifts' would take PoE 2's Wombgifts page (poe2/market.ts groupLabels).
    expect(overviewKind('Wombgift', () => 15)).toBe('unlisted')
    expect(slugForType('Wombgift')).toBe('wombgifts')
    // Scarabs stay: Standard still has them.
    expect(typeForSlug('scarabs')).toBe('Scarab')
  })

  it('sit in a Market side-list group', () => {
    const grouped = CATEGORY_GROUPS.flatMap(g => g.types)
    for (const [type] of NEW_330) expect(grouped).toContain(type)
    expect(grouped).toContain('Wombgift')
  })

  it('the Market map asks Threads and Astrolabes, and Scarabs only for a permanent league', async () => {
    const asked = (league: string) => {
      const urls: string[] = []
      return readVolumes(league, 1, async (url) => { urls.push(url); return new Response('', { status: 404 }) })
        .then(() => urls.map(u => /type=(\w+)/.exec(u)![1]))
    }
    const covens = await asked('Covens')
    expect(covens).toEqual(expect.arrayContaining(['Thread', 'Astrolabe']))
    expect(covens).not.toContain('Scarab')
    expect(covens).toEqual(EXCHANGE_TYPES)
    resetVolumeCache()
    expect(await asked('Standard')).toContain('Scarab')
  })

  it('PoE 2 keeps its own categories and slugs', async () => {
    const { POE2_EXCHANGE_TYPES } = await import('@/web/background/poe2/ninja')
    Data.useGameData('poe2')
    for (const [type] of NEW_330) expect(POE2_EXCHANGE_TYPES).not.toContain(type)
    expect(slugForType('Ritual')).toBe('omens')
    expect(slugForType('Essences')).toBe('essences')
    expect(isListedType('Essences')).toBe(false)
  })
})
