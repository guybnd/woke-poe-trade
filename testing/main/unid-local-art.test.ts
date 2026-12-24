// PoE 2 art shipped with the app (renderer public/images/poe2-art, from the
// game's files) is read by the unidentified-unique art guess from the overlay's
// own page server, and nothing else beside GGG's CDN.
import { describe, it, expect, vi } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'

vi.mock('electron', () => ({ net: { fetch: vi.fn() }, nativeImage: {}, screen: {} }))
const { LOCAL_ART } = await import('../../main/src/woke/unid-art')

const ITEMS = path.join(__dirname, '../../renderer/public/data/poe2/en/items.ndjson')

describe('unid art guess: shipped PoE 2 pictures', () => {
  it('takes the overlay page\'s own art paths only', () => {
    expect(LOCAL_ART.test('http://localhost:8585/images/poe2-art/Armours/Helmets/Uniques/Abyssus.png')).toBe(true)
    expect(LOCAL_ART.test('http://127.0.0.1:5173/images/poe2-art/Gems/Foo.png')).toBe(true)
    expect(LOCAL_ART.test('http://woke.localhost:8585/images/poe2-art/Gems/Foo.png')).toBe(true)
    expect(LOCAL_ART.test('http://localhost:8585/images/poe2-art/../../secret.png')).toBe(false)
    expect(LOCAL_ART.test('http://evil.example/images/poe2-art/a.png')).toBe(false)
    expect(LOCAL_ART.test('https://localhost:8585/images/poe2-art/a.png')).toBe(false)
    expect(LOCAL_ART.test('http://localhost:8585/images/other.png')).toBe(false)
  })

  it('every shipped PoE 2 picture\'s path passes', () => {
    const arts = fs.readFileSync(ITEMS, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l).localArt).filter(Boolean)
    expect(arts.length).toBeGreaterThan(500)
    // Built as the page builds it (UnidentifiedResolver's artUrl): new URL against its own address.
    expect(arts.filter((a: string) => !LOCAL_ART.test(new URL(a, 'http://localhost:8585/index.html').href))).toEqual([])
    expect(LOCAL_ART.test('http://localhost:8585/images/poe2-art/Weapons/Wand01.1x3.png')).toBe(true)
  })
})
