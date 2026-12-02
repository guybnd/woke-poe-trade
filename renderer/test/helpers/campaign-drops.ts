// What a new player sees drop on the way from Act 1 into yellow maps (Guy
// 2026-12-01: "almost everything we expect to show up for a new player with a
// new filter going through the campaign"), for the strictness corpus
// (testing/fixtures/drops/poe1-levels.json). Made from the game data at a
// few area levels: the supplies and currency that drop there, life, mana and
// utility flasks of the time, gems, plain, magic, linked and rare gear on
// the newest bases, jewels, early uniques and cards.
// WOKE_LEVELS_GEN=1 on filter-strictness-corpus.test.ts writes them into the
// fixture; the fixture, not this file, is what the test reads.
import { BASE_FACTS } from '@/web/woke/loot-filter/base-facts'
import BASE_RANKS from '@/web/woke/loot-filter/base-ranks.json'
import type { SourceItem } from './drop-corpus'
import { baseClasses } from './proof-items'

// Act 1, Act 3, Act 5, Act 8, Act 10, white maps (T3), yellow maps (T8).
// Acts 1, 2, 3, 4, 5, 6, 8, 9, 10; maps T1, T3, T6, T8, T11, T14 (Guy 2026-12-02:
// more configurations and item levels).
export const CAMPAIGN_AREAS = [5, 14, 23, 32, 41, 50, 57, 62, 66, 68, 70, 73, 75, 78, 81] as const

export interface CampaignDrop { group: string, area: number, item: SourceItem, stack?: number }

const CURRENCY = ['Scroll of Wisdom', 'Portal Scroll', 'Orb of Transmutation', 'Orb of Augmentation', 'Orb of Alteration', 'Orb of Chance', "Jeweller's Orb", 'Orb of Fusing', 'Chromatic Orb', 'Orb of Alchemy', 'Chaos Orb', 'Regal Orb', 'Blessed Orb', 'Orb of Scouring', 'Orb of Regret', 'Vaal Orb', "Gemcutter's Prism", "Glassblower's Bauble", "Armourer's Scrap", "Blacksmith's Whetstone", "Cartographer's Chisel", 'Exalted Orb', 'Divine Orb', 'Orb of Binding', 'Instilling Orb', 'Enkindling Orb', 'Silver Coin']
const SHARDS = ['Transmutation Shard', 'Alteration Shard', 'Alchemy Shard', 'Scroll Fragment']
const ESSENCES = ['Whispering Essence of Greed', 'Muttering Essence of Anger', 'Weeping Essence of Wrath', 'Wailing Essence of Hatred']
const SKILLS = ['Fireball', 'Frostbolt', 'Ground Slam', 'Cleave', 'Split Arrow', 'Raise Zombie', 'Arc', 'Leap Slam', 'Herald of Ash', 'Vitality', 'Flame Dash', 'Frostblink']
const SUPPORTS = ['Added Fire Damage Support', 'Onslaught Support', 'Melee Physical Damage Support', 'Spell Echo Support', 'Faster Attacks Support', 'Multistrike Support']
const CARDS = ['Rain of Chaos', 'Her Mask', 'The Gambler', 'Lucky Connections', 'The Lover', "Emperor's Luck", 'Humility', 'The Carrion Crow', 'Loyalty', 'The Hermit']
// Early uniques, unidentified (the filter sees their base), from this area level.
const UNIQUES: Array<[string, string, number]> = [
  ['Goldrim', 'Leather Cap', 1], ['Wanderlust', 'Wool Shoes', 1], ['Tabula Rasa', 'Simple Robe', 1], ['Lifesprig', 'Driftwood Wand', 1],
  ['Karui Ward', 'Jade Amulet', 5], ['Le Heup of All', 'Iron Ring', 1], ['Seven-League Step', 'Rawhide Boots', 1], ["Bisco's Collar", 'Gold Amulet', 8],
  ['Redbeak', 'Rusted Sword', 1], ["Ondar's Clasp", 'Rustic Sash', 1], ["Craiceann's Carapace", 'Golden Plate', 68]
]
const LIFE = ['Small', 'Medium', 'Large', 'Greater', 'Grand', 'Giant', 'Colossal', 'Sacred', 'Hallowed', 'Sanctified', 'Divine', 'Eternal']
const UTILITY = ['Quicksilver Flask', 'Granite Flask', 'Jade Flask', 'Quartz Flask', 'Silver Flask', 'Basalt Flask', 'Sulphur Flask', 'Ruby Flask', 'Sapphire Flask', 'Topaz Flask', 'Amethyst Flask', 'Bismuth Flask', 'Diamond Flask', 'Aquamarine Flask', 'Stibnite Flask', 'Gold Flask']
const SLOTS = ['Body Armours', 'Helmets', 'Gloves', 'Boots', 'Shields', 'One Hand Swords', 'Two Hand Axes', 'Bows', 'Wands', 'Rings', 'Amulets', 'Belts']

const dl = (b: string) => BASE_FACTS[b]?.[0] ?? 99
const size = (b: string): [number, number] => [BASE_FACTS[b]?.[1] ?? 1, BASE_FACTS[b]?.[2] ?? 1]

// Bases that don't drop as plain loot in the campaign or low maps: talismans,
// Heist, Breach, Atlas and league bases (our exotic ranks).
const EXOTIC = new Set([...BASE_RANKS.x1, ...BASE_RANKS.x2])
// The newest plain base of a class at this area level (the one a player wants).
function newest (cls: string, area: number): string | null {
  const all = [...baseClasses()].filter(([b, c]) => c === cls && BASE_FACTS[b] && dl(b) <= area && !EXOTIC.has(b)).map(([b]) => b)
  all.sort((a, b) => dl(b) - dl(a) || a.localeCompare(b))
  return all[0] ?? null
}

// The newest base of a class with this base rank (x2: exotic) at this area.
function ofRank (cls: string, rank: 'x2' | 'r1' | 'r2' | 'r3', area: number): string | null {
  const names = new Set(rank === 'x2' ? [...BASE_RANKS.x1, ...BASE_RANKS.x2] : BASE_RANKS[rank])
  const all = [...baseClasses()].filter(([b, c]) => c === cls && names.has(b) && BASE_FACTS[b] && dl(b) <= area && !/Talisman/.test(b)).map(([b]) => b)
  all.sort((a, b) => dl(b) - dl(a) || a.localeCompare(b))
  return all[0] ?? null
}

const item = (src: string, o: Partial<SourceItem> & { baseType: string, frame: number }): SourceItem => ({ src, name: '', typeLine: o.baseType, ...o })
const sockets = (groups: string[]) => groups.flatMap((g, i) => [...g].map(c => ({ group: i, sColour: c })))

export function campaignDrops (): CampaignDrop[] {
  const out: CampaignDrop[] = []
  for (const area of CAMPAIGN_AREAS) {
    const src = `campaign area ${area}`
    const add = (group: string, it: SourceItem, stack?: number) => out.push({ group, area, item: it, ...(stack ? { stack } : {}) })
    for (const n of CURRENCY) add('currency', item(src, { baseType: n, frame: 5, stack: 1 }))
    add('currency', item(src, { baseType: 'Portal Scroll', frame: 5, stack: 3 }), 3)
    add('currency', item(src, { baseType: 'Scroll of Wisdom', frame: 5, stack: 4 }), 4)
    for (const n of SHARDS) add('shards', item(src, { baseType: n, frame: 5, stack: 1 }))
    const gold = Math.max(5, area * 3)
    add('gold', item(src, { baseType: 'Gold', frame: 5, stack: gold }), gold)
    if (area >= 20) for (const n of ESSENCES) add('essences', item(src, { baseType: n, frame: 5, stack: 1 }))
    // Flasks: the newest life and mana size, the one before it, an old one.
    const lifes = LIFE.filter(s => dl(`${s} Life Flask`) <= area).reverse()
    const sizes: Array<[string, string | undefined]> = [['flask-newest', lifes[0]], ['flask-previous', lifes[1]], ['flask-old', lifes[3]]]
    for (const [g, s] of sizes) {
      if (!s) continue
      for (const kind of ['Life', 'Mana']) {
        add(g, item(src, { baseType: `${s} ${kind} Flask`, frame: 0, ilvl: area, quality: 0, size: [1, 2] }))
        add(g, item(src, { baseType: `${s} ${kind} Flask`, frame: 1, ilvl: area, quality: 0, size: [1, 2] }))
      }
    }
    add('flask-quality', item(src, { baseType: `${lifes[1] ?? lifes[0]} Life Flask`, frame: 0, ilvl: area, quality: 20, size: [1, 2] }))
    for (const u of UTILITY.filter(u => dl(u) <= area)) {
      add('flask-utility', item(src, { baseType: u, frame: 0, ilvl: area, quality: 0, size: [1, 2] }))
      add('flask-utility', item(src, { baseType: u, frame: 1, ilvl: area, quality: 0, size: [1, 2] }))
    }
    for (const g of SKILLS) add('gems', item(src, { baseType: g, frame: 4, gemLevel: 1, quality: 0 }))
    for (const g of SUPPORTS) add('gems', item(src, { baseType: g, frame: 4, gemLevel: 1, quality: 0 }))
    add('gems-quality', item(src, { baseType: 'Fireball', frame: 4, gemLevel: 1, quality: 12 }))
    for (const cls of SLOTS) {
      const b = newest(cls, area)
      if (!b) continue
      const [w, h] = size(b)
      const it = (frame: number, extra: Partial<SourceItem> = {}) => item(src, { baseType: b, frame, ilvl: area, size: [w, h], sockets: [], ...(frame ? { unidTier: 1 } : { unidTier: 0 }), ...extra })
      add('gear-white', it(0))
      add('gear-magic', it(1))
      add('gear-rare', it(2))
      // Sockets the class can roll: 6 on body armours, two-handers and bows,
      // 4 on helmets, gloves and boots, 3 on one-handers and shields.
      const most = /Body|Two Hand|Bows/.test(cls) ? 6 : /Helmets|Gloves|Boots/.test(cls) ? 4 : /Rings|Amulets|Belts/.test(cls) ? 0 : 3
      if (most >= 3) add('gear-rgb', it(0, { sockets: sockets(['RGB']) }))
      if (most >= 4) {
        add('gear-4link', it(0, { sockets: sockets(['RRGB']) }))
        add('gear-4link', it(1, { sockets: sockets(['GGBR']) }))
      }
      if (most >= 6) {
        add('gear-6socket', it(0, { sockets: sockets(['RG', 'B', 'R', 'G', 'B']) }))
        add('gear-5link', it(0, { sockets: sockets(['RRGGB', 'B']), links: 5 }))
        add('gear-6link', it(0, { sockets: sockets(['RRGGBB']), links: 6 }))
      }
    }
    add('jewels', item(src, { baseType: 'Crimson Jewel', frame: 1, ilvl: area, size: [1, 1] }))
    add('jewels', item(src, { baseType: 'Cobalt Jewel', frame: 2, ilvl: area, size: [1, 1] }))
    if (area >= 23) add('jewels', item(src, { baseType: 'Murderous Eye Jewel', frame: 2, ilvl: area, size: [1, 1] }))
    for (const [name, base, from] of UNIQUES) if (from <= area) add('uniques', item(src, { name, typeLine: base, baseType: base, frame: 3, ilvl: area, size: size(base) }))
    for (const c of CARDS) add('cards', item(src, { baseType: c, frame: 6, stack: 1 }))
  }
  // What a mapper hopes for, in white, yellow and red maps too (Guy's
  // comments, 2026-12-02): quality flasks, big gold piles, rares of a good
  // drop tier or with a mark, cluster jewels.
  for (const area of [...CAMPAIGN_AREAS, 83]) {
    const src = `${area < 68 ? 'campaign' : 'maps'} area ${area}`
    const add = (group: string, it: SourceItem, stack?: number) => out.push({ group, area, item: it, ...(stack ? { stack } : {}) })
    for (const n of [600, 3000, 12000]) add('gold-big', item(src, { baseType: 'Gold', frame: 5, stack: n }), n)
    if (area < 20) continue
    const life = LIFE.filter(s => dl(`${s} Life Flask`) <= area).reverse()[0]
    for (const q of [20, 25]) {
      for (const f of [`${life} Life Flask`, 'Quicksilver Flask', 'Granite Flask', 'Diamond Flask'].filter(f => dl(f) <= area)) {
        add('flask-quality', item(src, { baseType: f, frame: 0, ilvl: area, quality: q, size: [1, 2] }))
        add('flask-quality', item(src, { baseType: f, frame: 1, ilvl: area, quality: q, size: [1, 2] }))
      }
    }
    if (area < 68) {
      // Marked rares while levelling (review find: Strict hid them).
      for (const cls of ['Helmets', 'Rings']) {
        const b = newest(cls, area)
        if (!b) continue
        add('gear-marked', item(src, { baseType: b, frame: 2, ilvl: area, size: size(b), sockets: [], unidTier: 1, fractured: true }))
        add('gear-marked', item(src, { baseType: b, frame: 2, ilvl: area, size: size(b), sockets: [], unidTier: 1, synthesised: true }))
      }
      continue
    }
    for (const cls of ['Body Armours', 'Boots', 'Rings', 'Two Hand Axes']) {
      const b = newest(cls, area)
      if (!b) continue
      const rare = (extra: Partial<SourceItem>) => item(src, { baseType: b, frame: 2, ilvl: area, size: size(b), sockets: [], unidTier: 1, ...extra })
      for (const t of [3, 5]) add('gear-rare-tier', rare({ unidTier: t }))
      add('gear-marked', rare({ influences: ['shaper'] }))
      add('gear-marked', rare({ fractured: true }))
      add('gear-marked', rare({ synthesised: true }))
    }
    // Every base rank (exotic, 1, 2, 3) at drop tiers 1, 3 and 5, and magic
    // and rare gear with a mark (Guy: "chart different ranks and tiers").
    for (const cls of ['Body Armours', 'Boots', 'Rings', 'Two Hand Axes']) {
      for (const rank of ['x2', 'r1', 'r2', 'r3'] as const) {
        const b = ofRank(cls, rank, area)
        if (!b) continue
        const it = (frame: number, extra: Partial<SourceItem>) => item(src, { baseType: b, frame, ilvl: area, size: size(b), sockets: [], unidTier: 1, ...extra })
        for (const t of [1, 3, 5]) add(`rare-${rank}-t${t}`, it(2, { unidTier: t }))
        add('magic-marked', it(1, { fractured: true }))
        add('magic-marked', it(1, { influences: ['hunter'] }))
      }
    }
    add('jewels-marked', item(src, { baseType: 'Cobalt Jewel', frame: 2, ilvl: area, size: [1, 1], unidTier: 1, fractured: true }))
    add('jewels-marked', item(src, { baseType: 'Viridian Jewel', frame: 1, ilvl: area, size: [1, 1], unidTier: 1, fractured: true }))
    // Stacks, maps, fragments and gems as mappers find them (Guy 2026-12-02).
    for (const [n, k] of [['Chaos Orb', 3], ['Chaos Orb', 10], ['Scroll of Wisdom', 10], ['Orb of Transmutation', 5], ['Orb of Alteration', 6], ['Transmutation Shard', 10], ['Alchemy Shard', 20], ['Orb of Augmentation', 4]] as Array<[string, number]>) add('currency-stacks', item(src, { baseType: n, frame: 5, stack: k }), k)
    for (const c of ['Rain of Chaos', 'Her Mask', 'The Lover']) add('cards-stacks', item(src, { baseType: c, frame: 6, stack: 3 }), 3)
    const top = Math.min(16, Math.max(1, area - 67))
    for (const t of [...new Set([Math.max(1, top - 5), top, Math.min(16, top + 1)])]) {
      for (const frame of [0, 1, 2]) add('maps-tiers', item(src, { baseType: `Map (Tier ${t})`, frame }))
    }
    for (const f of ['Sacrifice at Dusk', 'Ambush Scarab']) add('fragments-early', item(src, { baseType: f, frame: 0, stack: 1 }))
    for (const [g, lvl, q] of [['Fireball', 20, 20], ['Vaal Grace', 1, 0], ['Empower Support', 1, 0], ['Enlighten Support', 1, 0], ['Awakened Added Fire Damage Support', 1, 0], ['Melee Physical Damage Support', 20, 0]] as Array<[string, number, number]>) add('gems-maps', item(src, { baseType: g, frame: 4, gemLevel: lvl, quality: q }))
    // Rares above the area's item level (T16: item level 84 and 86).
    if (area >= 83) {
      for (const cls of ['Body Armours', 'Boots', 'Rings']) {
        for (const rank of ['r1', 'r2', 'r3'] as const) {
          const b = ofRank(cls, rank, area)
          if (!b) continue
          for (const ilvl of [84, 86]) add(`rare-ilvl${ilvl}`, item(src, { baseType: b, frame: 2, ilvl, size: size(b), sockets: [], unidTier: 3 }))
        }
      }
    }
    for (const [base, n] of [['Small Cluster Jewel', 2], ['Medium Cluster Jewel', 4], ['Large Cluster Jewel', 8]] as Array<[string, number]>) {
      add('jewels-cluster', item(src, { baseType: base, frame: 2, ilvl: area, size: [1, 1], unidTier: 1, enchants: [`Adds ${n} Passive Skills`, 'Added Small Passive Skills grant: 12% increased Fire Damage'] }))
    }
  }
  return out
}

// The strictest level (0 Soft .. 6 Uber plus, -1 never) each group should
// show at, as recommended on the pick page (2026-12-02), given `now`, where
// the filter shows it today. Used only when WOKE_LEVELS_GEN=1 writes the
// fixture; after that the fixture is the source, and Guy's picks edit it.
// Soft through Strict is the campaign into yellow maps, Very strict red
// maps, Uber and Uber plus the high end (Guy 2026-12-01).
export function recommend (group: string, area: number, now: number): { show: number, why?: string } {
  const keep = { show: now }
  const atLeast = (lvl: number, why: string) => now >= lvl ? keep : { show: lvl, why }
  // Currency and fragments stay until Strict, bar single shards (Guy
  // 2026-12-02). Soft hides white and magic gear and old flasks like NeverSink
  // (Guy's pick B, Woke tuned page): those keep whatever the filter does.
  const plain = /^gear-(white|magic|rgb)$/.test(group) || group === 'flask-old'
  if (group === 'currency' || group === 'essences') return area < 68 && now < 3 ? { show: 6, why: 'levelling supply' } : atLeast(3, 'currency shows through Strict')
  if (area < 68) {
    if (plain) return keep
    if (/^gear-(rare|4link|6socket)$/.test(group) || ['shards', 'gold', 'gold-big', 'jewels'].includes(group)) return atLeast(0, 'Soft shows it')
    if (group === 'cards') return atLeast(0, 'Soft shows every currency item and card')
    return atLeast(3, 'campaign: shows through Strict')
  }
  if (group === 'gear-6link') return now === 6 ? keep : { show: 6, why: 'a 6-link shows at every strictness' }
  if (group === 'gear-5link') return atLeast(3, 'a 5-link shows through Strict')
  if (group === 'gear-6socket') return atLeast(3, 'a 6-socket item shows through Strict')
  if (group === 'flask-newest') return atLeast(1, 'the newest life and mana flasks show in maps through Regular')
  if (/^(gear-rare|gear-rare-tier|gear-marked|rare-)/.test(group)) return atLeast(2, 'every rare shows through Semi-strict')
  return plain || group === 'gear-4link' ? keep : atLeast(0, 'Soft shows it')
}
