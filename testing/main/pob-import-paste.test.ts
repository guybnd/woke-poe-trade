// Bug hunt 13 Dec: pasting a build into the Builds Import box, in both games.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { buildLinkRaw, decodePobCode } from '../../main/src/woke/pob-builds'
import { parseBuild } from '../../main/src/woke/pob-parse'
import { pastedBuildFile } from '../../renderer/src/web/woke/pob-builds/import-paste'

// A paste event as the Import box gets it.
function paste (text: string) {
  let prevented = false
  const e = { clipboardData: { getData: () => text } as unknown as DataTransfer, preventDefault: () => { prevented = true } }
  return { value: pastedBuildFile(e), prevented: () => prevented }
}
// What a one-line <input> keeps of a pasted value: no CR or LF.
const intoInput = (text: string) => text.replace(/[\r\n]/g, '')
const items = (d: ReturnType<typeof parseBuild>) => d.itemSets.flatMap(s => s.slots.map(x => `${x.slot}=${x.item.name}|${x.item.base}|${x.item.rarity}`))

describe('a build .xml pasted into Import keeps its lines', () => {
  for (const [dir, file, game] of [['pob', 'Showcase.xml', 'poe1'], ['pob-poe2', 'Forge Hammer Titan.xml', 'poe2']] as const) {
    it(`${game}: ${file}`, () => {
      const xml = fs.readFileSync(path.join(__dirname, '../fixtures', dir, file), 'utf8')
      const full = parseBuild(decodePobCode(xml, game))
      expect(items(full).length).toBeGreaterThan(1)
      const p = paste(xml)
      expect(p.prevented()).toBe(true)
      // The box's value is what main imports: the input never sees it.
      const imported = p.value ?? intoInput(xml)
      expect(imported).toBe(xml)
      const got = parseBuild(decodePobCode(imported, game))
      expect(items(got)).toEqual(items(full))
      expect(got.notes).toBe(full.notes)
    })
  }

  it('leaves links and PoB codes to the input', () => {
    for (const text of ['https://pobb.in/abc', 'eNrtfWl34ziy6O', '']) {
      const p = paste(text)
      expect(p.value).toBeNull()
      expect(p.prevented()).toBe(false)
    }
    // Leading spaces before the file's text still count.
    expect(paste('  \n<?xml version="1.0"?>\n<PathOfBuilding>\n</PathOfBuilding>').value).toContain('\n<PathOfBuilding>\n')
  })
})

describe('links pasted without https:// or with a ?query', () => {
  it('poe1', () => {
    expect(buildLinkRaw('pobb.in/abc123', 'poe1')).toBe('https://pobb.in/pob/abc123')
    expect(buildLinkRaw('www.pobb.in/abc123', 'poe1')).toBe('https://pobb.in/pob/abc123')
    expect(buildLinkRaw('poe.ninja/poe1/pob/xyz', 'poe1')).toBe('https://poe.ninja/poe1/pob/raw/xyz')
    expect(buildLinkRaw('https://pobb.in/abc123?utm=x', 'poe1')).toBe('https://pobb.in/pob/abc123')
    expect(buildLinkRaw('https://poe.ninja/poe1/pob/xyz#top', 'poe1')).toBe('https://poe.ninja/poe1/pob/raw/xyz')
    expect(buildLinkRaw('pob.codes/b/k9?x=1', 'poe1')).toBe('https://api.pob.codes/k9/raw')
    expect(buildLinkRaw('  maxroll.gg/poe/pob/xy12/  ', 'poe1')).toBe('https://maxroll.gg/poe/api/pob/xy12')
    // Still only the sites PoB imports from, and never a PoB code.
    expect(buildLinkRaw('example.com/pob/q1', 'poe1')).toBeNull()
    expect(buildLinkRaw('eNrtfWl34ziy6O_a/b', 'poe1')).toBeNull()
  })

  it('poe2', () => {
    expect(buildLinkRaw('pobb.in/abc123', 'poe2')).toBe('https://pobb.in/pob/abc123')
    expect(buildLinkRaw('www.pobb.in/abc123?x=1', 'poe2')).toBe('https://pobb.in/pob/abc123')
    expect(buildLinkRaw('poe.ninja/poe2/pob/7f3a', 'poe2')).toBe('https://poe.ninja/poe2/pob/raw/7f3a')
    expect(buildLinkRaw('poe2db.tw/pob/xyz#a', 'poe2')).toBe('https://poe2db.tw/pob/xyz/raw')
    expect(buildLinkRaw('maxroll.gg/poe/pob/abc12', 'poe2')).toBeNull()
  })
})
