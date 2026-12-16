// Ctrl+Space's PoE 2 item answers (search/poe2/cards.ts), on PoE 2's real item data.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { augmentLine, buildPoe2Index, splitAugments, kindOf, poe2Lookup, slotLabel, tradeQuery, modTierSections, gemSource, gemLevelSections } from '@/web/woke/search/poe2/cards'
import type { Poe2Deps, Poe2Item } from '@/web/woke/search/poe2/cards'
import { POE2_GROUPS, POE2_MOD_GROUP } from '@/web/woke/search/poe2/groups'
import { MOD_GROUP, chipOf } from '@/web/woke/search/groups'
import { kindOf as menuKindOf, refForNamespace } from '@/web/woke/ui/tooltip/item-menu-logic'
import type { Poe2ItemTextFile, Poe2UniqueFile } from '@/assets/data/poe2/wiki'
import { Poe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import type { Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { poe2Answers } from '@/web/woke/search/poe2/answers'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const ITEMS: Poe2Item[] = readFileSync(join(__dirname, '../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l))
const index = buildPoe2Index(ITEMS)

const read = <T>(file: string): T => JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2', file), 'utf8'))
const UNIQUES = read<Poe2UniqueFile>('uniques.json').uniques
const TEXT = read<Poe2ItemTextFile>('item-text.json')
const WIKI: Poe2Deps['wiki'] = { unique: n => UNIQUES[n], gem: n => TEXT.gems[n], stackable: n => TEXT.stackables[n] }

const PRICES: Record<string, number> = { 'Omen of Light': 900, 'Adept Rune': 2, 'Exalted Orb': 1.5 }
const deps = (over: Partial<Poe2Deps> = {}): Poe2Deps => ({
  price: (name) => PRICES[name] ?? null,
  divine: 400,
  prices: 'loaded',
  canPrice: () => true,
  tradeUrl: (q) => `trade:${JSON.stringify(q)}`,
  ...over
})
const search = (q: string, over?: Partial<Poe2Deps>) => poe2Lookup(index, deps(over))(q, null as never)

describe('PoE 2 item index', () => {
  it('has one entry per name and kind, with every base a unique is on', () => {
    const ab = index.entries.filter(e => e.name === 'Ab Aeterno')
    expect(ab).toHaveLength(1)
    expect(ab[0].bases).toEqual(['Grand Cuisses', 'Runemastered Grand Cuisses'])
    expect(index.uniquesOn.get('Grand Cuisses')).toContain('Ab Aeterno')
    // A rune's copies merge into one, mods not repeated.
    const adept = index.entries.filter(e => e.name === 'Adept Rune')
    expect(adept).toHaveLength(1)
    expect(adept[0].mods).toEqual([{ slots: 'Any gear', line: '+9 to Dexterity' }])
  })
  it('sorts each item into its kind', () => {
    const kind = (n: string) => index.byName.get(n)!.kind
    expect(kind('Ab Aeterno')).toBe('unique')
    expect(kind('Adherent Cuffs')).toBe('base')
    expect(kind('Accelerated Growth')).toBe('gem')
    expect(kind('Waystone (Tier 15)')).toBe('waystone')
    expect(kind('Adept Rune')).toBe('rune')
    expect(kind('Omen of Light')).toBe('omen')
    expect(kind('Exalted Orb')).toBe('currency')
    expect(kindOf({ name: 'x', refName: 'x', namespace: 'ITEM', craftable: { category: 'MapFragment' } })).toBe('other')
  })
  it('spans the defences of a base listed more than once', () => {
    const ar = index.byName.get('Ascetic Garb')!.item.armour!
    expect(ar.ev![0]).toBeLessThan(ar.ev![1])
  })
  it('leaves quest items out', () => {
    expect(index.entries.some(e => e.item.craftable?.category === 'QuestItem')).toBe(false)
  })
})

describe('rune mod lines', () => {
  it('fills the numbers as the game shows them', () => {
    expect(augmentLine({ string: '# to Dexterity', values: [9] })).toBe('+9 to Dexterity')
    expect(augmentLine({ string: '#% increased Spirit', values: [-25] })).toBe('25% reduced Spirit')
    expect(augmentLine({ string: '#% more maximum Life', values: [-15] })).toBe('15% less maximum Life')
    expect(augmentLine({ string: 'Allies in your Presence deal # to # added Attack Physical Damage', values: [12, 18] })).toBe('Allies in your Presence deal 12 to 18 added Attack Physical Damage')
    expect(augmentLine({ string: 'Corrupting will always result in change', values: [1, 1] })).toBe('Corrupting will always result in change')
    expect(augmentLine({ string: 'Prevent #% of Damage from Deflected Hits if you\'ve\nDeflected no Hits Recently', values: [5] })).toBe("Prevent 5% of Damage from Deflected Hits if you've Deflected no Hits Recently")
  })
  it('gives each stat of a split mod its own value', () => {
    const mods = (n: string) => index.byName.get(n)!.mods.map(m => m.line)
    expect(mods('Rune of Accumulation')).toEqual(expect.arrayContaining(['Gain 3 Life per Enemy Hit with Attacks', 'Gain 1 Mana per Enemy Hit with Attacks']))
    expect(mods('Idol of the Martyr')).toEqual(expect.arrayContaining(['Meta Skills gain 40% increased Energy', '25% reduced Spirit']))
    expect(mods("Atziri's Soul Core of Inoculation")).toContain('+2% to Chaos Resistance for each Corrupted Item Equipped')
    // A single row with two numbers keeps both.
    expect(splitAugments([{ categories: ['Helmet'], string: 'deal # to # added', values: [12, 18] }])[0].values).toEqual([12, 18])
  })
  it('names where a mod applies', () => {
    expect(slotLabel(['Wand', 'Staff'])).toBe('Wands and staves')
    expect(slotLabel(['Helmet', 'Body Armour', 'Boots', 'Gloves', 'Buckler', 'Focus', 'Shield'])).toBe('Armour')
    expect(slotLabel(['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff'])).toBe('Martial weapons')
    expect(slotLabel(['Helmet'])).toBe('Helmets')
  })
})

describe('PoE 2 item search', () => {
  it('finds a unique with its base, price and links', () => {
    const card = search('ab aeterno').find(c => c.name === 'Ab Aeterno')!
    expect(card.group).toBe(POE2_GROUPS.unique)
    expect(card.sub).toBe('Unique boots')
    expect(card.sections.find(s => s.label === 'Bases')!.rows).toEqual([
      { label: 'Grand Cuisses', item: { name: 'Grand Cuisses' } },
      { label: 'Runemastered Grand Cuisses', item: { name: 'Runemastered Grand Cuisses' } }
    ])
    // Enter price checks it; the rest are an item row's buttons.
    expect(card.actions).toEqual([{ label: 'Price check', checkItem: { name: 'Ab Aeterno', namespace: 'UNIQUE' } }])
    expect(card.item).toEqual({
      name: 'Ab Aeterno',
      namespace: 'UNIQUE',
      trade: 'trade:{"name":"Ab Aeterno"}',
      wiki: 'https://www.poe2wiki.net/wiki/Ab_Aeterno',
      db: 'https://poe2db.tw/us/Ab_Aeterno',
      dbName: 'poe2db'
    })
    expect(card.tip).toEqual({ name: 'Ab Aeterno' })
  })
  it('lists a base with its defences and uniques', () => {
    const card = search('grand cuisses').find(c => c.name === 'Grand Cuisses')!
    expect(card.group).toBe(POE2_GROUPS.base)
    expect(card.sections.find(s => s.label === 'Uniques on this base')!.rows!.map(r => r.label)).toContain('Ab Aeterno')
    expect(tradeQuery({ name: 'Grand Cuisses', kind: 'base' })).toEqual({ type: 'Grand Cuisses' })
  })
  it('shows the item level a base drops from, once the drop levels are in', () => {
    const drops = read<{ drops: Record<string, number> }>('base-drops.json').drops
    expect(drops['Gold Ring']).toBe(40)
    // Every drop level names a base the item data has.
    expect(Object.keys(drops).filter(n => !index.byName.has(n))).toEqual([])
    const row = (over?: Partial<Poe2Deps>) => search('gold ring', over).find(c => c.name === 'Gold Ring')!.sections[0].rows!.find(r => r.label === 'Drops from item level')
    expect(row({ dropLevel: n => drops[n] })?.value).toBe('40')
    expect(row()).toBeUndefined()
  })
  it('prices from poe.ninja, in the row and the result line', () => {
    const card = search('omen of light').find(c => c.name === 'Omen of Light')!
    expect(card.sub).toBe('Omen · 2.3 div')
    expect(card.sections[0].rows![0]).toMatchObject({ label: 'poe.ninja', chaos: 900 })
    const unpriced = search('omen of light', { price: () => null, prices: 'loading' }).find(c => c.name === 'Omen of Light')!
    expect(unpriced.sections[0].rows![0]).toMatchObject({ value: 'Prices still loading', dim: true })
  })
  it("shows a rune's mods by slot", () => {
    const card = search('adept rune').find(c => c.name === 'Adept Rune')!
    expect(card.group).toBe(POE2_GROUPS.rune)
    expect(card.sections.find(s => s.label === 'Any gear')!.text).toEqual(['+9 to Dexterity'])
  })
  it('finds waystones and gems', () => {
    expect(search('waystone (tier 15').find(c => c.name === 'Waystone (Tier 15)')!.sub).toBe('Waystone, tier 15')
    expect(search('accelerated growth').find(c => c.name === 'Accelerated Growth')!.sub).toBe('Support gem')
  })
  it('shows a gem\'s numbers by level, once they\'re in', () => {
    const file = read<{ levels: number[], requires: number[], gems: Record<string, import('@/web/woke/search/poe2/cards').Poe2GemLevels> }>('gem-levels.json')
    // Every level a gem goes to, for the level table.
    expect(file.levels).toEqual(Array.from({ length: 40 }, (_, i) => i + 1))
    // Every gem and support it names is one the item data has.
    const gems = new Set(index.entries.filter(e => e.kind === 'gem').map(e => e.name))
    expect(Object.keys(file.gems).filter(n => !gems.has(n))).toEqual([])
    expect(Object.values(file.gems).flatMap(g => g.supports ?? []).filter(n => !gems.has(n))).toEqual([])
    // No game markup or unread numbers left.
    expect(JSON.stringify(file.gems, (k, v) => k === 'requires' || k === 'attributes' ? undefined : v)).not.toMatch(/\[\w|\{\w/)
    const fireball = file.gems.Fireball
    // 1.0's numbers (0.5: 224 to 336 for all three; the 1.0 table layout reads the same for all three).
    expect(fireball.levels!['20']).toEqual({ cost: '104 Mana', lines: ['Deals 266 to 399 Fire Damage', 'Explosion: Deals 266 to 399 Fire Damage', 'Firebolts: Deals 266 to 399 Fire Damage'] })
    expect(fireball.quality).toBe('+10% chance to fire 2 additional Projectiles')
    const card = search('fireball', { wiki: WIKI, gemLevels: n => ({ ...file.gems[n], requires: file.gems[n].requires ?? file.requires }) }).find(c => c.name === 'Fireball')!
    // As poedb: a row per level, a column per number that changes; the
    // bolt's, explosion's and firebolts' damage share one column.
    const i = card.sections.findIndex(s => s.label === 'By level')
    const table = card.sections[i].table!
    expect(table.numeric).toBe(true)
    // A line's column is headed by the game's own wording, the lines sharing it on hover (Guy, 13 Dec, pick B).
    expect(table.head).toEqual(['Level', 'Char level', 'Int', 'Mana', { text: 'Deals # to # Fire Damage', title: 'Deals # to # Fire Damage · Explosion: Deals # to # Fire Damage · Firebolts: Deals # to # Fire Damage' }])
    // From its uncut tier (Fireball: 3) to level 40 (Guy, 12 Dec).
    expect(table.rows.map(r => r.cells[0])).toEqual(Array.from({ length: 38 }, (_, n) => String(n + 3)))
    const texts = (lvl: number) => table.rows[lvl - 3].cells.map(c => typeof c === 'string' ? c : c.text)
    expect(texts(20)).toEqual(['20', '90', '157', '104', '266–399'])
    expect(texts(40)).toEqual(['40', '90', '157', '629', '3561–5342'])
    // Int by character level, as the game shows it (Guy, 13 Dec: "what about
    // stat requirement?"): Fireball needs 14 Int at 3, 65 at 10.
    expect([3, 10].map(l => texts(l)[2])).toEqual(['14', '65'])
    // A number that changes every level isn't lit: only a stepping one is.
    expect(table.rows[1].cells[2]).not.toHaveProperty('hi')
    // Levels past 20 fold away behind one button; no legend under the table.
    expect(table.fold).toBe(18)
    expect(table.rows[table.fold!].level).toBe(21)
    expect(table.foldLabel).toBe('Levels 21 to 40')
    expect(card.sections[i + 1]?.text?.join('') ?? '').not.toMatch(/^#/)
    // GGG's recommended supports are gone (Guy: redundant).
    expect(card.sections.some(s => s.label === 'Recommended supports')).toBe(false)
    // The tooltip above the table moves level with the mouse wheel.
    const tipSection = card.sections.find(s => s.tip)!
    expect(tipSection.tip!.level).toEqual({ at: 3, min: 3, max: 40 })
    expect(tipSection.tipAt!(30).level?.at).toBe(30)
    expect(tipSection.tipAt!(30).sections.flat().map(l => l.map(p => p.text).join(''))).toContain('Deals 952 to 1428 Fire Damage')
    // A gem cut only from a level 13 uncut gem starts its table there.
    const fb = search('flameblast', { wiki: WIKI, gemLevels: n => ({ ...file.gems[n], requires: file.gems[n].requires ?? file.requires }) }).find(c => c.name === 'Flameblast')!
    expect(fb.sections.find(s => s.label === 'By level')!.table!.rows[0].cells[0]).toBe('13')
    // A line whose wording moves with its number is one column (review, 12 Dec):
    // Disengage's "a Frenzy Charge" is 1 of "# Frenzy Charges".
    const dis = gemLevelSections({ levels: { 1: { lines: ['Grants a Frenzy Charge on Parried Consumption'] }, 2: { lines: ['Grants 2 Frenzy Charges on Parried Consumption'] } } })
    expect(dis[0].table!.rows.map(r => r.cells.map(c => typeof c === 'string' ? c : c.text))).toEqual([['1', '1'], ['2', '2']])
    expect(dis[0].table!.head[1]).toEqual({ text: 'Grants # Frenzy Charges on Parried Consumption', title: 'Grants # Frenzy Charges on Parried Consumption' })
    // A steady "a" stays a word (review): Arctic Armour's "a Stage" isn't a 1 column.
    const steady = gemLevelSections({ levels: { 1: { lines: ['Gains a Stage every 1.25 seconds'] }, 2: { lines: ['Gains a Stage every 1 seconds'] } } })
    expect(steady[0].table!.rows.map(r => r.cells.map(c => typeof c === 'string' ? c : c.text))).toEqual([['1', '1.25 s'], ['2', '1 s']])
    expect(steady[0].table!.head[1]).toMatchObject({ text: 'Gains a Stage every # seconds' })
    // "36% reduced" then "4% increased" reads -36 then 4.
    const flip = gemLevelSections({ levels: { 1: { lines: ['36% reduced Skill Effect Duration'] }, 2: { lines: ['4% increased Skill Effect Duration'] } } })
    expect(flip[0].table!.rows.map(r => r.cells.map(c => typeof c === 'string' ? c : c.text))).toEqual([['1', '-36%'], ['2', '4%']])
    // Quality numbers through the game's display handlers, worded for 20% quality
    // ("+1 metre", the game file's "{0:+d}% more").
    expect(file.gems['Frostflame Nova'].quality).toBe('+1 metre to wave radius')
    expect(file.gems['Eternal Rage'].quality).toBe('Regenerate +0.5 Rage per second')
    expect(file.gems.Barrage.quality).toBe('Repeats deal +5% more Damage')
    expect(file.gems['Raging Spirits'].quality).toBe('Limit +2 Summoned Raging Spirits')
    // The support, not an ascendancy's or a unique's copy of the name.
    expect(JSON.stringify(file.gems.Unleash)).not.toMatch(/Empowered Skill's cast time/)
    // The skill itself, not the ammo or reservation stub granted first.
    expect(file.gems.Blink.levels!['1']).toMatchObject({ cooldown: 4.5, lines: ['Teleports 4 metres'] })
    expect(file.gems.Blink.cast).toBe(0.7)
    expect(file.gems['Defiance Banner'].static?.length).toBeGreaterThan(2)
    expect(file.gems['Explosive Shot'].quality).toBe('30% more Ignite Magnitude')
    // Per minute costs read per second; no Ward costs; no empty lines.
    expect(Object.values(file.gems).flatMap(g => Object.values(g.levels ?? {}).map(r => r.cost ?? '')).filter(c => /Minute|Ward/.test(c))).toEqual([])
    expect(Object.values(file.gems).flatMap(g => [...g.static ?? [], ...Object.values(g.levels ?? {}).flatMap(r => r.lines ?? [])]).filter(l => !l.trim())).toEqual([])
    // A second set's lines carry its label.
    expect(fireball.static).toContain('Explosion: Explosion radius is 1.7 metres')
    // Breakpoints (Guy, 13 Dec): Entangle's fissure limit is 4, 4, 4, 4, then 5
    // at 5, 6 at 9: lit only where it steps, its header naming those levels.
    const ent = gemLevelSections({ ...file.gems.Entangle, requires: file.gems.Entangle.requires ?? file.requires })[0].table!
    const col = ent.head.findIndex(h => typeof h !== 'string' && h.title === 'Limit # Fissures')
    expect(ent.head[col]).toEqual({ text: 'Limit # Fissures', title: 'Limit # Fissures', sub: 'steps at 5 9 13 17' })
    const cellAt = (lvl: number, k: number) => ent.rows.find(r => r.level === lvl)!.cells[k] as { text: string, hi?: boolean }
    expect([1, 2, 3, 4, 5, 6, 9].map(l => cellAt(l, col).text)).toEqual(['4', '4', '4', '4', '5', '5', '6'])
    expect(ent.rows.filter(r => r.level! <= 20 && (r.cells[col] as { hi?: boolean }).hi).map(r => r.level)).toEqual([5, 9, 13, 17])
    // "1 to 1" reads 1; level 1 needs level 1, not "–".
    // The part a line is about sits on a small line over its wording.
    const vines = ent.head.findIndex(h => typeof h !== 'string' && h.pre === 'Vines' && h.text === 'Deals # to # Physical Damage')
    // A Str/Int gem: half of each, 86 and 86 at 20.
    expect(['Str', 'Int'].map(a => (ent.rows.find(r => r.level === 20)!.cells[ent.head.indexOf(a)] as { text: string }).text)).toEqual(['86', '86'])
    expect([cellAt(1, vines).text, cellAt(2, vines).text, cellAt(3, vines).text]).toEqual(['1', '1–2', '2'])
    expect(cellAt(1, 1).text).toBe('1')
    // Units from the wording: Despair's 1.5 metres, -35% chaos res, 8 seconds.
    const desp = gemLevelSections({ ...file.gems.Despair, requires: file.requires })[0].table!
    expect(desp.rows[0].cells.map(c => typeof c === 'string' ? c : c.text)).toEqual(expect.arrayContaining(['1.5 m', '-35%', '8 s']))
    // One stat worded two ways is one column: "Limit 1 Volcano" / "Limit 2
    // Volcanoes", and Arctic Armour's "every second" at level 9.
    const volc = gemLevelSections({ ...file.gems.Volcano, requires: file.requires })[0].table!
    const limit = volc.head.flatMap((h, k) => typeof h !== 'string' && /Limit/.test(h.title ?? '') ? [k] : [])
    expect(limit).toHaveLength(1)
    expect(volc.rows.map(r => (r.cells[limit[0]] as { text: string }).text)).not.toContain('–')
    const arctic = gemLevelSections({ ...file.gems['Arctic Armour'], requires: file.requires })[0].table!
    const stage = arctic.head.findIndex(h => typeof h !== 'string' && /Stage/.test(h.title ?? ''))
    expect(arctic.head.filter(h => typeof h !== 'string' && /Stage/.test(h.title ?? ''))).toHaveLength(1)
    expect((arctic.rows.find(r => r.level === 9)!.cells[stage] as { text: string }).text).toBe('1 s / 3')
    // Every skill: every column is headed by words, none is a bare "#".
    for (const [n, g] of Object.entries(file.gems)) {
      const t = gemLevelSections({ ...g, requires: g.requires ?? file.requires })[0]?.table
      for (const h of t?.head ?? []) {
        const text = typeof h === 'string' ? h : h.text
        expect(text, n).toMatch(/[A-Za-z]{3}/)
        expect(text, n).not.toMatch(/^#\d*$/)
      }
    }
    // Without the file: the card as before.
    expect(search('fireball').find(c => c.name === 'Fireball')!.sections.some(s => s.label === 'By level')).toBe(false)
  })
  it('finds runes and cores by their mods', () => {
    const hits = search('dexterity').filter(c => c.group === POE2_MOD_GROUP)
    expect(hits.map(c => c.name)).toContain('Adept Rune')
    expect(hits.find(c => c.name === 'Adept Rune')!.sub).toBe('+9 to Dexterity · Any gear')
    // Priced first.
    expect(hits[0].name).toBe('Adept Rune')
  })
  it('needs two letters, and three for the middle of a word', () => {
    expect(search('a')).toEqual([])
    expect(search('ute').some(c => c.name === 'Fortitude')).toBe(false)
  })
  it('has no trade link without a league', () => {
    const card = search('omen of light', { tradeUrl: () => null }).find(c => c.name === 'Omen of Light')!
    expect(card.item!.trade).toBeNull()
  })
  it('opens the trade site on Enter when the price check cannot price it', () => {
    const card = search('omen of light', { canPrice: () => false }).find(c => c.name === 'Omen of Light')!
    expect(card.actions).toEqual([{ label: 'Trade site', url: 'trade:{"type":"Omen of Light"}' }])
  })
  it('price checks a card as its own kind, not by its name', () => {
    // Briarpatch is a gem and a unique in PoE 2.
    expect(menuKindOf(refForNamespace('Briarpatch', 'GEM'))).toBe('gem')
    expect(menuKindOf(refForNamespace('Briarpatch', 'UNIQUE'))).toBe('unique')
    expect(menuKindOf(refForNamespace('Omen of Light', 'ITEM'))).toBe('item')
  })
  it('puts its groups under the Items chip', () => {
    for (const g of [...Object.values(POE2_GROUPS), POE2_MOD_GROUP]) expect(chipOf(g)).toBe('items')
  })
})

describe('PoE 2 cards with the wiki text', () => {
  const wikiSearch = (q: string) => search(q, { wiki: WIKI })
  it("shows a unique's mods, flavour and where it drops", () => {
    const card = wikiSearch('ab aeterno').find(c => c.name === 'Ab Aeterno')!
    expect(card.sections.find(s => s.label === 'Mods')!.text).toContain('Dodge Roll avoids all Hits')
    expect(card.sections.find(s => s.label === 'Where it drops')!.text).toEqual(['Drops from The Arbiter of Ash.'])
    expect(card.sections[0].rows!.find(r => r.label === 'Requires level')!.value).toBe('65')
  })
  it("shows a gem's own tooltip, with no bare labels", () => {
    const card = wikiSearch('spark').find(c => c.name === 'Spark')!
    // Its tooltip in place of rows of labels (Guy: "why not show the actual gem tooltip").
    const tip = card.sections.find(s => s.tip)!.tip!
    // The header says what kind of skill it is, as the game's does; the other tags are the first line.
    expect(tip).toMatchObject({ name: 'Spark', base: 'Spell', frame: 'gem-b', left: [0] })
    const lines = tip.sections.flatMap(s => s.map(l => l.map(p => p.text).join('')))
    expect(lines[0]).toBe('Projectile, Lightning, Duration, Repeatable')
    // "Level: N" under its tags, as the game's skill tooltip has it (the wheel moves it).
    if (tip.level) expect(lines[1]).toBe(`Level: ${tip.level.at}`)
    else expect(lines.some(l => l.startsWith('Level:'))).toBe(false)
    expect(lines.some(l => l.startsWith('Launch a spray'))).toBe(true)
    expect(tip.source).toMatchObject({ text: 'Uncut Skill Gem', item: 'Uncut Skill Gem' })
    // No Tags, Attribute, Gem tier or Requires level rows: they're in the tooltip.
    expect(card.sections[0].rows!.map(r => r.label)).toEqual(['poe.ninja'])
  })
  it('says what an omen and a currency do', () => {
    expect(wikiSearch('omen of light').find(c => c.name === 'Omen of Light')!.sections.some(s => s.text?.[0]?.includes('Orb of Annulment'))).toBe(true)
    expect(wikiSearch('exalted orb').find(c => c.name === 'Exalted Orb')!.sections.some(s => s.text?.[0] === 'Augments a Rare item with a new random modifier')).toBe(true)
  })
  it('finds uniques by their mods, as PoE 1 does', () => {
    const hits = wikiSearch('dodge roll avoids').filter(c => c.group === MOD_GROUP)
    expect(hits.map(c => c.name)).toContain('Ab Aeterno')
    expect(hits.find(c => c.name === 'Ab Aeterno')!.sub).toBe('Dodge Roll avoids all Hits')
  })
  it('has no unique mod search without the wiki text', () => {
    expect(search('dodge roll avoids').filter(c => c.group === MOD_GROUP)).toEqual([])
  })
})

describe('what a PoE 2 base can roll', () => {
  const tiers = new Poe2ModTiers(read<Poe2ModTierFile>('mod-tiers.json'))
  const baseMods = (base: Poe2Item) => {
    const kind = tiers.kindOf({ name: base.name, category: base.craftable?.category ?? '', tags: base.tags })
    return kind ? tiers.mods(kind) : []
  }
  it('lists prefixes and suffixes at their best tier', () => {
    const card = search('ascetic garb', { baseMods }).find(c => c.name === 'Ascetic Garb')!
    const pre = card.sections.find(s => s.label === 'Prefixes')!.table!
    expect(pre.head).toEqual(['Best tier', 'Tiers', 'Item level'])
    expect(pre.rows.length).toBeGreaterThan(3)
    expect(card.sections.find(s => s.label === 'Suffixes')!.table!.rows.length).toBeGreaterThan(3)
  })
  it('keeps the mods of one family apart', () => {
    const rows = modTierSections([
      { name: 'a', gen: 'prefix', family: 'WeaponDamageTypePrefix', level: 1, text: '(10-20)% increased Fire Damage', weight: 100, tier: 1, tiers: 1 },
      { name: 'b', gen: 'prefix', family: 'WeaponDamageTypePrefix', level: 1, text: '(10-20)% increased Cold Damage', weight: 100, tier: 1, tiers: 1 }
    ])[0].table!.rows.map(r => r.cells[0])
    expect(rows).toEqual(['(10-20)% increased Cold Damage', '(10-20)% increased Fire Damage'])
  })
  it('lists each mod once, the commonest first', () => {
    const rows = modTierSections([
      { name: 'a', gen: 'prefix', family: 'Life', level: 1, text: '+(10-20) to maximum Life', weight: 1000, tier: 3, tiers: 3 },
      { name: 'b', gen: 'prefix', family: 'Life', level: 60, text: '+(80-90) to maximum Life', weight: 100, tier: 1, tiers: 3 },
      { name: 'c', gen: 'prefix', family: 'Mana', level: 5, text: '+(5-9) to maximum Mana', weight: 200, tier: 1, tiers: 1 }
    ])
    expect(rows[0].table!.rows.map(r => r.cells)).toEqual([['+(80-90) to maximum Life', '3', '60'], ['+(5-9) to maximum Mana', '1', '5']])
  })
  // Guy (12 Dec): "where we show affixes we should allow dropdown to see tiers".
  it('opens each affix to every tier: values, item level and weight', () => {
    const rows = modTierSections([
      { name: 'a', gen: 'prefix', family: 'Life', level: 1, text: '+(10-20) to maximum Life', weight: 1000, tier: 3, tiers: 3 },
      { name: 'b', gen: 'prefix', family: 'Life', level: 60, text: '+(80-90) to maximum Life', weight: 100, tier: 1, tiers: 3 },
      { name: 'c', gen: 'prefix', family: 'Life', level: 30, text: '+(40-50) to maximum Life', weight: 0, tier: 2, tiers: 3 },
      { name: 'd', gen: 'prefix', family: 'Hybrid', level: 78, text: '(39-42)% increased Evasion Rating\n+(33-39) to maximum Mana', weight: 50, tier: 1, tiers: 1 }
    ])[0].table!.rows
    expect(rows[0].ladder).toEqual([
      { tier: 1, min: 0, max: 0, level: 60, text: '80–90', weight: 100 },
      { tier: 2, min: 0, max: 0, level: 30, text: '40–50' },
      { tier: 3, min: 0, max: 0, level: 1, text: '10–20', weight: 1000 }
    ])
    expect(rows[1].ladder![0].text).toBe('39–42 / 33–39')
  })
  // Review (12 Dec): "an additional Projectile" and "2 additional Projectiles"
  // are one affix, and a fixed number beside a range stays.
  it('keeps one ladder across singular and plural wording, and fixed numbers', () => {
    const rows = modTierSections([
      { name: 'a', gen: 'prefix', family: 'AdditionalProjectiles', level: 80, text: 'Fires 2 additional Projectiles', weight: 10, tier: 1, tiers: 2 },
      { name: 'b', gen: 'prefix', family: 'AdditionalProjectiles', level: 40, text: 'Fires an additional Projectile', weight: 10, tier: 2, tiers: 2 },
      { name: 'c', gen: 'prefix', family: 'Phys', level: 1, text: 'Adds (1-2) to 3 Physical Damage to Attacks', weight: 10, tier: 1, tiers: 1 }
    ])[0].table!.rows
    expect(rows).toHaveLength(2)
    expect(rows.find(r => r.ladder!.length === 2)!.ladder!.map(s => s.text)).toEqual(['2', '1'])
    expect(rows.find(r => r.ladder!.length === 1)!.ladder![0].text).toBe('1–2 to 3')
  })
  it("opens a real PoE 2 base's affixes to its 1.0 tiers", () => {
    const card = search('viper cap', { baseMods }).find(c => /Viper Cap$/.test(c.name))!
    const life = card.sections.find(s => s.label === 'Prefixes')!.table!.rows.find(r => /maximum Life$/.test(String(r.cells[0])))!
    expect(life.ladder!.length).toBe(Number(life.cells[1]))
    expect(life.ladder![0]).toMatchObject({ tier: 1, level: Number(life.cells[2]) })
    expect(life.ladder!.every((s, i) => s.tier === i + 1)).toBe(true)
  })
})

describe('PoE 2 answers', () => {
  const DAY = 86400e3
  const ctx = (over: Partial<LookupContext> = {}): LookupContext => ({ price: () => null, items: [], tools: new Set(), divine: null, now: 10 * DAY, league: { name: 'Rise of the Abyssal', startedAt: 7.5 * DAY }, ...over })
  it('explains the bench recipe (renamed in 1.0)', () => {
    expect(poe2Answers('vendor recipe', ctx()).find(c => c.group === 'Vendor recipes')!.name).toBe("Forgemaster's Bench: three items into one")
    expect(poe2Answers('reforge', ctx()).some(c => c.id === 'poe2:reforge')).toBe(true)
  })
})

describe('where to get PoE 2 gems', () => {
  it('names the uncut gem and its level', () => {
    expect(gemSource('Spark', TEXT.gems.Spark)!.sub).toBe('Uncut Skill Gem, level 1+')
    expect(gemSource('Herald of Ice', TEXT.gems['Herald of Ice'])!.sub).toBe('Uncut Spirit Gem, level 4+')
    expect(gemSource('Abiding Hex', TEXT.gems['Abiding Hex'])!.sub).toBe('Uncut Support Gem, level 2+')
    expect(gemSource('Nothing', undefined)).toBeNull()
    // A persistent minion is a skill gem; a gem with no tier isn't engraved.
    expect(gemSource('Skeletal Sniper', TEXT.gems['Skeletal Sniper'])!.sub).toBe('Uncut Skill Gem, level 1+')
    expect(gemSource('Bow Shot', TEXT.gems['Bow Shot'])).toBeNull()
  })
  it('shows for the closest gems in a search', () => {
    const cards = search('herald of ice', { wiki: WIKI })
    expect(cards.find(c => c.group === 'Where to get gems')!.name).toBe('Where to get Herald of Ice')
  })
})

describe('PoE 2 launch countdown', () => {
  it('counts down to 1.0\'s hour (11 December 19:00 UTC)', () => {
    const at = (y: number, m: number, d: number, h: number) => poe2Answers('countdown', { price: () => null, items: [], tools: new Set(), divine: null, now: Date.UTC(y, m, d, h), league: null }).find(c => c.id === 'poe2:next-league')
    expect(at(2026, 10, 30, 19)!.name).toBe('Path of Exile 2 1.0 launches in 11 days')
    expect(at(2026, 11, 10, 1)!.name).toBe('Path of Exile 2 1.0 launches in 42 hours')
    expect(at(2026, 11, 11, 18)!.name).toBe('Path of Exile 2 1.0 launches in 1 hour')
    expect(at(2026, 11, 11, 19)).toBeUndefined()
  })
})
