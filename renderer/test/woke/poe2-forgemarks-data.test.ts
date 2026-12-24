// public/data/poe2/forgemarks.json, built from the game files by
// scripts/build-poe2-forgemarks.mjs (it came from poe2db before 2026-12-20).
// poe2db had no Cannons list (Trarthan Cannons roll 3 Bloodforged suffixes in the
// game) and wording slips the Craft tool showed as they were: "Leech 1%" (the game
// says 30%), "Legacy of Mage's Legacy", "+1 Charm Slots", "canalso", leftover
// "[Impales]" markup, "VampiricTrigger", and "(-50-30)% reduced" for the game's
// "(-30-50)% increased". Real data: the shipped file and the app's stats.ndjson.
// PoE 1 has no Bloodmarks: its data has no such file.
import { describe, it, expect } from 'vitest'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { modLines, legacyNames, diffForgemarks } from '../../scripts/build-poe2-forgemarks.mjs'

const DATA = join(__dirname, '../../public/data')
const forge = JSON.parse(readFileSync(join(DATA, 'poe2/forgemarks.json'), 'utf8')) as { source: string, level: number, blood: Record<string, Array<{ text: string, vials: string[] }>> }
const statsText = readFileSync(join(DATA, 'poe2/en/stats.ndjson'), 'utf8')
const rows = Object.entries(forge.blood).flatMap(([kind, list]) => list.map(r => ({ kind, ...r })))

// A stats.ndjson matcher for a line, its roll ranges read as their high end. A
// wording the game wraps ("can\nalso") reads as one line here, as the Craft tool shows it.
const esc = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
const matchers = statsText.split('\n').filter(Boolean).flatMap(l => (JSON.parse(l) as { matchers: Array<{ string: string }> }).matchers
  .map(m => new RegExp('^\\+?' + m.string.trim().replace(/\n/g, ' ').split('#').map(esc).join('[+-]?\\d+(?:\\.\\d+)?') + '$', 'i')))
const concrete = (line: string) => line.replace(/\((-?[\d.]+)--?([\d.]+)\)/g, '$2').replace(/\(([A-Za-z]+)-([A-Za-z]+)\)/, '$2')
const parses = (line: string) => matchers.some(re => re.test(concrete(line)))

describe('PoE 2 forgemarks.json from the game files', () => {
  it('Cannons have their 3 Bloodforged suffixes (Bloodvial of Komaki)', () => {
    expect(forge.blood.Cannons?.map(r => r.text)).toEqual([
      '(15-25)% chance to double Projectiles of Merging Skills',
      'The final bolt of Crossbow Attacks inflicts Bleeding on Hit',
      'Trigger Ice Fragments when you Hit a Frozen enemy'
    ])
    for (const r of forge.blood.Cannons) expect(r.vials).toEqual(['Komaki'])
  })

  it('words each suffix as the game does', () => {
    const texts = new Set(rows.map(r => r.text))
    for (const t of [
      'Opening Blows Leech 30% of Physical Attack Damage as Life',
      'Legacy of (Amethyst-Topaz)',
      '+1 Charm Slot',
      'Skills which can be boosted by Elemental Ground Surfaces can also be Boosted by Blood Ground',
      'Impales (1-2) times on Hit with Slam Skills',
      'Pinned you inflict on Rare or Unique targets can be Consumed +1 time before being removed',
      'Curse Skills have (-30-50)% increased Skill Effect Duration',
      'Your Sand Disks are Vampiric\nTrigger Blood Pool when your Sand Disks expire'
    ]) expect(texts, t).toContain(t)
    for (const r of rows) expect(r.text, `${r.kind}: ${r.text}`).not.toMatch(/[[\]]|canalso|Mage's Legacy|Slots|[a-z][A-Z]/)
  })

  it('every line reads as a stat the price check knows', () => {
    const lost = rows.flatMap(r => r.text.split('\n').filter(l => !parses(l)).map(l => `${r.kind}: ${l}`))
    expect(lost).toEqual([])
  })

  it('keeps the shape the Craft tool reads: level 65, the four Bloodvials by gear (Eldra on shields and foci since 1.0.1)', () => {
    expect(forge.level).toBe(65)
    expect(forge.source).toMatch(/^game files \d/)
    const byVial = (v: string) => [...new Set(rows.filter(r => r.vials.includes(v)).map(r => r.kind.replace(/_(str|dex|int)(_(dex|int))*$/, '')))].sort()
    expect(byVial('Rithva')).toEqual(['Amulets', 'Rings'])
    expect(byVial('Sevira')).toEqual(['Amulets', 'Belts'])
    expect(byVial('Eldra')).toEqual(['Body_Armours', 'Boots', 'Bucklers', 'Foci', 'Gloves', 'Helmets', 'Shields'])
    expect(byVial('Komaki')).toContain('Cannons')
    expect(byVial('Komaki')).not.toContain('Rings')
  })

  it('PoE 1 has no Bloodforged data', () => {
    expect(existsSync(join(DATA, 'en/forgemarks.json'))).toBe(false)
    expect(existsSync(join(DATA, 'poe1/forgemarks.json'))).toBe(false)
  })
})

describe('build-poe2-forgemarks helpers', () => {
  const legacy = legacyNames(statsText)
  it('rejoins a wrapped line, drops markup, names the Legacy range', () => {
    expect(modLines(['Skills which can be boosted by [ElementalGround|Elemental Ground Surfaces] can\nalso be [BloodGroundBoost|Boosted by Blood Ground]'], legacy))
      .toBe('Skills which can be boosted by Elemental Ground Surfaces can also be Boosted by Blood Ground')
    expect(modLines(['[Impales] (1-2) times on [Hit] with [Slam|Slam] Skills'], legacy)).toBe('Impales (1-2) times on Hit with Slam Skills')
    expect(modLines(['Legacy of (1-14)'], legacy)).toBe('Legacy of (Amethyst-Topaz)')
    expect(modLines(['Your Sand Disks are [VampiricSandDisks|Vampiric]', '[Trigger] Blood Pool when your Sand Disks expire'], legacy))
      .toBe('Your Sand Disks are Vampiric\nTrigger Blood Pool when your Sand Disks expire')
  })
  it('reports rows added, removed and vials changed', () => {
    const before = { blood: { Rings: [{ text: 'a', vials: ['Rithva'] }, { text: 'b', vials: ['Rithva'] }] } }
    const after = { blood: { Rings: [{ text: 'a', vials: ['Rithva', 'Sevira'] }, { text: 'c', vials: ['Rithva'] }] } }
    expect(diffForgemarks(before, after)).toEqual(['+ Rings: "c" (Rithva)', '- Rings: "b" (Rithva)', '~ Rings: "a" vials Rithva -> Rithva, Sevira'])
  })
})
