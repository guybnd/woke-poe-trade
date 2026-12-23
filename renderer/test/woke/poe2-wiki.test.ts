// PoE 2 data from poe2wiki.net (data/poe2/uniques.json, item-text.json, bosses.json),
// loaded only in PoE 2.
import { describe, it, expect, afterEach } from 'vitest'
import * as Data from '@/assets/data'
import { loadPoe2Bosses, loadPoe2ItemText, loadPoe2Uniques, notWorldDrop } from '@/assets/data/poe2/wiki'
import { buildBosses, buildGems, buildStackables, buildUniques, linkedPages, monsterBox, plainText, withDropFlags } from '../../scripts/build-poe2-wiki-data.mjs'

describe('PoE 2 wiki data', () => {
  afterEach(() => { Data.useGameData('poe1') })

  it('is not loaded in PoE 1', async () => {
    Data.useGameData('poe1')
    await expect(loadPoe2Uniques()).rejects.toThrow(/only loaded in PoE 2/)
    await expect(loadPoe2Bosses()).rejects.toThrow(/only loaded in PoE 2/)
  })

  it('uniques: base, mod lines, flavour lines, restricted drops', async () => {
    Data.useGameData('poe2')
    const u = await loadPoe2Uniques()
    expect(u.get('Ab Aeterno')).toMatchObject({ base: 'Grand Cuisses', level: 65, restricted: true, from: ['The Arbiter of Ash'] })
    expect(u.get('Ab Aeterno')?.explicit).toContain('(15-30)% increased Movement Speed')
    const mageblood = u.get('Mageblood')
    expect(mageblood?.implicit).toContain('Has (1-2) Charm Slots') // (1-3) up to 0.5
    // Angle-bracket mod text isn't an HTML tag.
    expect(mageblood?.explicit).toContain('<Random Mage\'s Legacy modifier>')
    expect(mageblood?.flavour?.length).toBeGreaterThan(1)
    expect(u.get('constructor')).toBeUndefined()
    expect(Object.keys(u.file.uniques).length).toBeGreaterThan(300)
    for (const [name, row] of Object.entries(u.file.uniques)) {
      expect(row.base, name).toBeTruthy()
      // No wiki markup left.
      expect(JSON.stringify(row), name).not.toMatch(/\[\[|\{\{|<\/?(span|br|em|div)\b|&[a-z]+;|&#\d+;/i)
    }
    expect(await loadPoe2Uniques()).toBe(u)
  })

  // The wiki: "It cannot be chanced" (Guy 2026-12-22: The Fallen Formation
  // was on the chancing list). A Warlord's unique, one that never drops, one
  // out of the game: none is a world drop. One the wiki says can drop
  // anywhere (Vile Communion, "It can be chanced") is.
  it('marks the uniques a Chance Orb can\'t make', async () => {
    Data.useGameData('poe2')
    const u = await loadPoe2Uniques()
    expect(u.get('The Fallen Formation')).toMatchObject({ base: 'Lamellar Mail', restricted: true, from: ['Eldra, Warlord of Rathmire'] })
    expect(u.get('The Sands of Time')).toMatchObject({ base: 'Chronal Sceptre', restricted: true })
    for (const name of ['The Fallen Formation', 'The Sands of Time', 'The Dancing Dervish', 'Blessed Bonds', 'Ab Aeterno']) expect(notWorldDrop(u.get(name)), name).toBe(true)
    for (const name of ['Vile Communion', 'Nighthowl', 'Original Sin', 'Killjoy']) expect(notWorldDrop(u.get(name)), name).toBe(false)
    expect(notWorldDrop(undefined)).toBe(false)
  })

  it('gems and stackables for Ctrl+Space', async () => {
    Data.useGameData('poe2')
    const t = await loadPoe2ItemText()
    expect(t.gem('Fireball')).toMatchObject({ class: 'active', attr: 'intelligence', tags: expect.arrayContaining(['Spell', 'Fire']) })
    expect(t.gem('Fireball')?.text).toMatch(/ball of Fire/)
    expect(t.gem('Abiding Hex')?.class).toBe('support')
    expect(t.stackable('Exalted Orb')).toMatchObject({ class: 'StackableCurrency', text: expect.stringMatching(/new random modifier/) })
    expect(t.stackable('Omen of Abyssal Echoes')?.class).toBe('Omen')
    expect(t.stackable('Adept Rune')?.augment).toMatchObject({ type: 'Rune', stats: expect.arrayContaining([expect.stringMatching(/Dexterity/)]) })
    expect(t.gem('constructor')).toBeUndefined()
    const all = JSON.stringify(t.file)
    expect(all).not.toMatch(/\[\[|\{\{|<\/?(span|br|em|div)\b|&[a-z]+;|&#\d+;/i)
  })

  it('bosses by Client.txt area id', async () => {
    Data.useGameData('poe2')
    const b = await loadPoe2Bosses()
    expect(b.get('The Rust King')).toMatchObject({ areas: ['G1_5'], weak: ['lightning'] })
    expect(b.inArea('G1_5')).toContain('The Rust King')
    expect(b.inArea('MapUberBoss_Monolith')).toContain('The Arbiter of Ash')
    expect(b.hasBoss('G1_5')).toBe(true)
    expect(b.hasBoss('G1_town')).toBe(false)
    expect(b.inArea('constructor')).toEqual([])
    // Every area a boss names lists the boss back, and the other way round.
    for (const [name, boss] of Object.entries(b.file.bosses)) {
      for (const id of boss.areas ?? []) expect(b.inArea(id), `${name} in ${id}`).toContain(name)
    }
    for (const [id, area] of Object.entries(b.file.areas)) {
      for (const name of area.bosses) expect(b.get(name)?.areas, `${id} has ${name}`).toContain(id)
    }
  })

  it('every boss a restricted unique names is a known page or boss', async () => {
    Data.useGameData('poe2')
    const [u, b] = await Promise.all([loadPoe2Uniques(), loadPoe2Bosses()])
    const named = Object.values(u.file.uniques).flatMap(r => r.from ?? []).filter(p => b.get(p))
    expect(named.length).toBeGreaterThan(10)
  })
})

describe('PoE 2 wiki script', () => {
  it('turns wiki markup into text', () => {
    expect(plainText('Drops from [[The Arbiter of Ash]] in [[Map:X|the Burning Monolith]].')).toBe('Drops from The Arbiter of Ash in the Burning Monolith.')
    expect(plainText('a&lt;br&gt;b', { lines: true })).toBe('a\nb')
    // The game's line between an item's properties and its mods.
    expect(plainText('1 use remaining&lt;span class=&quot;item-stat-separator -unique&quot;&gt;&lt;/span&gt;Area is odd', { lines: true })).toBe('1 use remaining\nArea is odd')
    expect(plainText('{{ql|Trial of the Ancestors (Quest)|Trial of the Ancestors}} {{il|Runed Skull Cap}} {{c|quest|Heathen!}}')).toBe('Trial of the Ancestors Runed Skull Cap Heathen!')
    expect(linkedPages('[[the Red Vale]] [[File:x.png]] [[The Red Vale|vale]] [[B#top]]')).toEqual(['The Red Vale', 'B'])
  })

  it('reads a MonsterBox, nested templates and all', () => {
    const box = monsterBox('intro {{MonsterBox\n| name = The Rust King\n| level = 5\n| location = [[The Red Vale]]\n| resistance = {{res|phys}} {{res|fire}}\n| weakness = {{res|light|weak}}\n}}\nmore {{Other}}')
    expect(box).toMatchObject({ name: 'The Rust King', level: '5', location: '[[The Red Vale]]', weakness: '{{res|light|weak}}' })
    expect(monsterBox('no box')).toBeNull()
  })

  it('places bosses in areas by name, only the ones with a boss when names repeat', () => {
    const areas = [
      { id: 'G1_5', name: 'The Red Vale', 'boss monster ids': 'M/RustKing' },
      { id: 'Sanctum_1', name: 'Trial of the Sekhemas', 'boss monster ids': 'M/Zarokh' },
      { id: 'Sanctum_1_Foyer_1', name: 'Trial of the Sekhemas', 'boss monster ids': null },
      { id: 'Old', name: 'Gone', 'boss monster ids': 'M/X', 'removal version': '0.2.0' }
    ]
    const pages = [
      { title: 'The Rust King', wikitext: '{{MonsterBox\n| name = The Rust King\n| location = [[Red Vale]]\n| weakness = {{res|light|weak}}\n}}' },
      { title: 'Zarokh', wikitext: '{{MonsterBox\n| location = [[Trial of the Sekhemas]]\n}}' },
      { title: 'No box', wikitext: 'text' }
    ]
    const out = buildBosses(areas, pages)
    expect(out.bosses['The Rust King']).toEqual({ location: 'Red Vale', areas: ['G1_5'], weak: ['lightning'] })
    expect(out.bosses.Zarokh.areas).toEqual(['Sanctum_1'])
    expect(out.areas.G1_5).toEqual({ name: 'The Red Vale', bosses: ['The Rust King'], bossCount: 1 })
    expect(out.areas.Old).toBeUndefined()
    expect(out.bosses['No box']).toBeUndefined()
  })

  it('--drops-only takes the drop fields from a fresh build and leaves mods as they are', () => {
    const current = {
      A: { base: 'Lamellar Mail', explicit: ['old mod'], flavour: ['f'] },
      B: { base: 'Lapis Amulet', restricted: true, drop: 'Drops from X.', from: ['X'] },
      C: { base: 'Plate Belt', noDrop: true, removed: true, variants: [{ base: 'Plate Belt' }] },
      D: { base: 'Gold Ring', restricted: true }
    }
    const built = {
      A: { base: 'Lamellar Mail', explicit: ['new mod'], restricted: true, drop: 'Drops from Eldra.', from: ['Eldra'] },
      B: { base: 'Lapis Amulet', explicit: ['x'] },
      C: { base: 'Plate Belt' }
    }
    const out = withDropFlags(current, built) as Record<string, Record<string, unknown>>
    expect(out.A).toEqual({ base: 'Lamellar Mail', explicit: ['old mod'], flavour: ['f'], restricted: true, drop: 'Drops from Eldra.', from: ['Eldra'] })
    expect(Object.keys(out.A)).toEqual(['base', 'explicit', 'flavour', 'restricted', 'drop', 'from'])
    expect(out.B).toEqual({ base: 'Lapis Amulet' })
    // Out of the game stays out, whatever the wiki says now.
    expect(out.C).toEqual({ base: 'Plate Belt', removed: true, variants: [{ base: 'Plate Belt' }] })
    // Not on the wiki this time: kept as it was.
    expect(out.D).toBe(current.D)
  })

  it('keeps the first live row of a unique, other live versions as variants', () => {
    const u = buildUniques([
      { name: 'A', 'base item': 'Old Base', 'removal version': '0.2.0', 'drop enabled': '0' },
      { name: 'A', 'base item': 'New Base', 'required level': '40', 'explicit stat text': '(10-20)% to [[Fire Resistance|fire]]&lt;br&gt;&lt;Random modifier&gt;', 'flavour text': 'x&lt;br&gt;y', 'is drop restricted': '1', 'drop text': 'From [[Boss]].' },
      { name: 'A', 'base item': 'Variant Base', 'explicit stat text': 'Other' },
      // Same base and mods as the main row: not a variant.
      { name: 'A', 'base item': 'New Base', 'explicit stat text': '(10-20)% to fire&lt;br&gt;&lt;Random modifier&gt;' },
      { name: 'A', 'base item': 'Gone Base', 'removal version': '0.3.0' }
    ])
    expect(u.A).toEqual({
      base: 'New Base', level: 40, explicit: ['(10-20)% to fire', '<Random modifier>'], flavour: ['x', 'y'], restricted: true, drop: 'From Boss.', from: ['Boss'],
      variants: [{ base: 'Variant Base', explicit: ['Other'] }]
    })
  })

  it('picks the real gem over an item-granted copy of the same name', () => {
    const gems = buildGems([
      { name: 'Spark', 'class id': 'Active Skill Gem', 'gem tags': 'Trigger,Cold', 'primary attribute': 'none' },
      { name: 'Spark', 'class id': 'Active Skill Gem', 'gem tags': 'Spell', 'primary attribute': 'intelligence', 'gem tier': '1' }
    ])
    expect(gems.Spark).toMatchObject({ tags: ['Spell'], attr: 'intelligence', tier: 1 })
  })

  it('merges two pages for one boss name', () => {
    const areas = [
      { id: 'G1_12', name: 'Freythorn', 'boss monster ids': 'M/K' },
      { id: 'RitualLeagueBoss', name: 'Crux of Nothingness', 'boss monster ids': 'M/K2' }
    ]
    const out = buildBosses(areas, [
      { title: 'The King in the Mists', wikitext: '{{MonsterBox\n| name = The King in the Mists\n| level = 80\n| location = [[Crux of Nothingness]]\n}}' },
      { title: 'The King in the Mists (Freythorn)', wikitext: '{{MonsterBox\n| name = The King in the Mists\n| level = 10\n| location = [[Freythorn]]\n| damage = Cold\n}}' }
    ])
    expect(out.bosses['The King in the Mists']).toEqual({ location: 'Crux of Nothingness, Freythorn', areas: ['G1_12', 'RitualLeagueBoss'], damage: 'Cold' })
    expect(out.areas.G1_12.bosses).toEqual(['The King in the Mists'])
    expect(out.areas.RitualLeagueBoss.bosses).toEqual(['The King in the Mists'])
  })

  it('reads gem and stackable rows (aliased fields come back with underscores)', async () => {
    const gems = buildGems([
      { name: 'G', 'class id': 'Support Skill Gem', 'gem tags': 'Support,Curse', 'primary attribute': 'intelligence', 'gem tier': '2', 'required level': '1', 'gem description': 'Supports [[Curse]]&lt;br&gt;skills.' },
      { name: 'Old', 'class id': 'Active Skill Gem', 'removal version': '0.3.0' }
    ])
    expect(gems).toEqual({ G: { class: 'support', tags: ['Support', 'Curse'], attr: 'intelligence', tier: 2, level: 1, text: 'Supports Curse skills.' } })
    const st = buildStackables([
      { name: 'R', 'class id': 'SoulCore', 'augment type': 'Rune', 'augment stat text': 'Armour: +1 to [[Life]]', 'augment limit': null, 'help text': 'Socket it.' },
      { name: 'C', 'class id': 'StackableCurrency', description: 'Rerolls a [[Rare]] item', 'augment stat text': null }
    ])
    expect(st).toEqual({
      C: { class: 'StackableCurrency', text: 'Rerolls a Rare item' },
      R: { class: 'SoulCore', augment: { type: 'Rune', stats: ['Armour: +1 to Life'] }, help: 'Socket it.' }
    })
  })
})
