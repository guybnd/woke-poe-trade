// The tree art's spare copies (public/spare-tree), used when a sheet can't be
// downloaded.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, vi, afterEach } from 'vitest'
import { loadSheets } from '@/web/woke/pob-builds/tree-draw'
import { spareSheet } from '@/web/woke/pob-builds/spare-sheets'
import type { TreeArt } from '@/web/woke/pob-builds/passive-tree'

const PUBLIC = path.join(__dirname, '../../public')
const passive = JSON.parse(fs.readFileSync(path.join(PUBLIC, 'data/tree/passive-tree.json'), 'utf8')) as TreeArt

// Images that load only when `loads` says so.
function images (loads: (url: string) => boolean) {
  const asked: string[] = []
  vi.stubGlobal('Image', class {
    onload?: () => void
    onerror?: () => void
    url = ''
    set src (url: string) {
      this.url = url
      asked.push(url)
      setTimeout(() => { if (loads(url)) this.onload?.(); else this.onerror?.() }, 0)
    }
  })
  return asked
}
const isOwn = (url: string) => url.startsWith('/spare-tree/')

describe('spare tree sheets', () => {
  afterEach(() => { vi.unstubAllGlobals() })

  it('has every sheet the PoE 1 passive tree names (else npm run spare-tree)', () => {
    for (const { url } of Object.values(passive.sprites)) {
      const spare = spareSheet(url)
      expect(spare, url).not.toBeNull()
      expect(fs.existsSync(path.join(PUBLIC, spare!))).toBe(true)
    }
  })

  it('has none for another version of a sheet', () => {
    expect(spareSheet('https://web.poecdn.com/image/passive-skill/skills-3.jpg?00000000')).toBeNull()
  })

  it('a sheet that fails is drawn from its spare', async () => {
    const asked = images(isOwn)
    const sheets = await loadSheets(passive)
    const urls = new Set(Object.values(passive.sprites).map(s => s.url))
    expect(new Set(sheets.keys())).toEqual(urls)
    expect(asked.filter(isOwn)).toHaveLength(urls.size)
  })

  it('no spare is asked for while the sheets load', async () => {
    const asked = images(() => true)
    await loadSheets(passive)
    expect(asked.some(isOwn)).toBe(false)
  })

  it('a sheet with no spare is left out, as before', async () => {
    images(() => false)
    const art: TreeArt = { groups: [], sprites: { frame: { url: 'https://example.test/x.png?1', coords: {} } } }
    expect((await loadSheets(art)).size).toBe(0)
  })
})
