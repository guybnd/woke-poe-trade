// Builds PoE 2's items.ndjson (public/data/poe2/en) from the trade site's item
// list (api/trade2/data/items: every base, gem and unique it can search) and
// the game's base items, classes and runes (scripts/game-data/poe2-sources.mjs). The trade site's bulk exchange list (data/static) gives the
// exchange tags.
//
// A few fields no export carries are kept from the file being replaced (see
// `prev`): item art (the trade site's icon urls, which hold a hash we can't
// work out), and a unique's fixed stats (lines the price check shouldn't
// search because every copy has them).
//
// Pure functions only; refresh-poe2-data.mjs reads the sources and writes.

import { STATIC_SKIPPED } from '../../scripts/poe2-trade-sync.mjs'

// What a rune or soul core's category names, as item classes.
const MARTIAL = ['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff', 'TrapTool']
const CASTER = ['Staff', 'Wand']
const ARMOUR_CLASSES = { 'Body Armour': 1, Boots: 1, Gloves: 1, Helmet: 1, Shield: 1, Buckler: 1, Focus: 1 }
const ARMOUR = ['Helmet', 'Body Armour', 'Boots', 'Gloves', 'Buckler', 'Focus', 'Shield']
export const AUGMENT_CLASSES = {
  All: [...MARTIAL, ...CASTER, ...ARMOUR, 'Sceptre'],
  'Martial Weapon': MARTIAL,
  'Caster Weapon': [...CASTER, 'Sceptre'],
  'Wand or Staff': CASTER,
  // "Weapon" in the game: sceptres too.
  'Martial Or Caster Weapon': [...MARTIAL, ...CASTER, 'Sceptre'],
  'Martial Weapon Wand or Staff': [...MARTIAL, ...CASTER],
  Armour: ARMOUR,
  // The game's "Shields" are every shield and buckler (its TargetItemClasses):
  // a Shield-only rune line shows on bucklers too (trade listings have them).
  Shield: ['Shield', 'Buckler'],
  'Shield or Buckler': ['Shield', 'Buckler'],
  // Targe, Tower Shield and Crest Shield are kinds of the app's Shield class,
  // told apart by the base's tags (augment-runes.ts augmentClasses).
  'Buckler or Targe': ['Buckler', 'Targe'],
  'Non-parrying Shields': ['Tower Shield', 'Crest Shield'],
  'Two Handed Weapon': ['Warstaff', 'Two Hand Mace', 'Talisman', 'Crossbow', 'Bow', 'Staff'],
  Quarterstaff: ['Warstaff'],
  'One Hand Mace or Quarterstaff': ['One Hand Mace', 'Warstaff'],
  'Quarterstaff or Spear': ['Warstaff', 'Spear'],
  'Crossbow Bow or Spear': ['Spear', 'Crossbow', 'Bow'],
  'Maces or Talisman': ['One Hand Mace', 'Two Hand Mace', 'Talisman'],
  // 1.0's Ancient Runes.
  Sword: ['One Hand Sword', 'Two Hand Sword'],
  Trap: ['TrapTool']
}

// Uniques the trade site lists under an older name than the game's.
// (The Road Warrior, Byrnabas and Splinter of Lorrata were here as The
// Immortan, Brynabas and Splinter of Loratta, the game's internal names: since
// 1.0 the trade site lists them by their shown names, and a search by the old
// one found nothing.)
export const UNIQUE_RENAMES = {
  "Sekhema's Resolve": "Sekhema's Resolve Fire"
}

// Exchange entries whose tag the price check must not use for the item (one
// entry for many items, or a tag for a different listing).
const NO_TRADE_TAG = /precursor-tablet|idol-of-estazunti|gaze|waystone/

/** A base's tags, as the mod tables match them ("str_armour", "ezomyte_basetype"). */
export const tagsOf = b => [...new Set(b.tags.filter(t => t !== 'default'))]

const plain = s => s.replace(/\[([^|\]]*)\|([^\]]*)\]/g, '$2').replace(/\[([^\]|]*)\]/g, '$1')

/**
 * @param src {
 *   tradeItems: [[group, name, type, disc]] (api/trade2/data/items),
 *   tradeStatic: [[group, id, text, image?]] (data/static),
 *   baseItems, itemClasses, augments (poe2-sources.mjs),
 *   stats: the built stats lines (for a rune's wording and trade id),
 *   prev: the items lines being replaced (art, fixed stats)
 * }
 */
export function buildItems (src) {
  const bases = Object.entries(src.baseItems)
    .filter(([, b]) => b.name && b.release_state !== 'unreleased')
    .map(([id, b]) => ({ id, ...b }))
  const basesByName = new Map()
  for (const b of bases) {
    if (!basesByName.has(b.name)) basesByName.set(b.name, [])
    basesByName.get(b.name).push(b)
  }
  // 1.0 gave Targes and Crest Shields their own categories; the app keeps all shields as Shield
  // (their tags tell str, str/dex and str/int apart), as the trade site's armour.shield does.
  const SHIELD_CATEGORIES = new Set(['Targe', 'CrestShield', 'TowerShield'])
  const categoryOf = cls => { const c = src.itemClasses[cls]?.category_id; return SHIELD_CATEGORIES.has(c) ? 'Shield' : c }

  const prevKey = i => `${i.namespace}|${i.refName}|${i.unique?.base ?? ''}`
  const prev = new Map((src.prev ?? []).map(i => [prevKey(i), i]))

  const out = []
  const seen = new Set()
  // An item can reach the exchange list before the search list (1.0.1's
  // Essence of the Sanguar): its text is a base's name too.
  const exchangeOnly = (src.tradeStatic ?? [])
    .filter(([group, , text]) => text && !STATIC_SKIPPED.has(group))
    .map(([, , text]) => ['exchange', undefined, text])
  for (const [group, name0, type, disc] of [...src.tradeItems, ...exchangeOnly]) {
    if (disc && !name0) continue
    if (name0) {
      const name = UNIQUE_RENAMES[name0] ?? name0
      const key = `UNIQUE|${name}|${type}`
      if (seen.has(key)) continue
      seen.add(key)
      const base = (basesByName.get(type) ?? [])[0]
      // The price check finds a unique by the name its copy shows: the trade
      // site's, which can be an older one than the game's.
      const item = { name: name0, refName: name, namespace: 'UNIQUE', unique: { base: type } }
      const fixed = prev.get(key)?.unique?.fixedStats
      if (fixed) item.unique.fixedStats = fixed
      if (base) {
        // One line for every base of that name (Shrine Sceptre: one per element), so every tag.
        item.tags = [...new Set(basesByName.get(type).flatMap(tagsOf))]
        item.w = base.inventory_width
        item.h = base.inventory_height
      }
      out.push(item)
      continue
    }
    const namespace = group === 'gem' && !type.startsWith('Uncut') ? 'GEM' : 'ITEM'
    const key = `${namespace}|${type}`
    if (seen.has(key) || (group === 'exchange' && seen.has(`GEM|${type}`))) continue
    seen.add(key)
    for (const base of basesByName.get(type) ?? []) {
      const category = categoryOf(base.item_class)
      if (!category) continue
      const item = { name: type, refName: type, namespace, tags: tagsOf(base), craftable: { category }, w: base.inventory_width, h: base.inventory_height }
      const p = base.properties ?? {}
      const armour = {}
      if (p.armour?.max) armour.ar = [p.armour.min, p.armour.max]
      if (p.evasion?.max) armour.ev = [p.evasion.min, p.evasion.max]
      if (p.energy_shield?.max) armour.es = [p.energy_shield.min, p.energy_shield.max]
      if (Object.keys(armour).length || base.item_class in ARMOUR_CLASSES) item.armour = armour
      if (namespace === 'GEM') item.gem = { awakened: false, transfigured: false }
      const tier = /^Waystone \(Tier (\d+)\)$/.exec(type)
      if (tier) item.map = { tier: Number(tier[1]) }
      const augment = augmentOf(src.augments[base.id], src.stats, src.statHashes)
      if (augment.length) item.augment = augment
      out.push(item)
    }
  }

  // Exchange tags and art for currency-like items, from the bulk exchange list.
  const statics = new Map()
  for (const [group, id, text, image] of src.tradeStatic ?? []) if (!statics.has(text)) statics.set(text, { id, image, group })
  for (const item of out) {
    const s = statics.get(item.refName)
    if (s && item.namespace !== 'UNIQUE' && !NO_TRADE_TAG.test(s.id) && !STATIC_SKIPPED.has(s.group)) item.tradeTag = s.id
    item.icon = prev.get(prevKey(item))?.icon ?? (s?.image ? `https://web.poecdn.com${s.image}` : '%NOT_FOUND%')
    item.localArt = prev.get(prevKey(item))?.localArt
  }

  return out
    .sort((a, b) => a.namespace < b.namespace ? -1 : a.namespace > b.namespace ? 1 : a.refName < b.refName ? -1 : a.refName > b.refName ? 1 : 0)
    .map(i => {
      const o = { name: i.name, refName: i.refName, namespace: i.namespace }
      if (i.unique) o.unique = i.unique
      o.icon = i.icon
      o.tags = i.tags ?? []
      if (i.tradeTag) o.tradeTag = i.tradeTag
      if (i.craftable) o.craftable = i.craftable
      o.w = i.w ?? 1
      o.h = i.h ?? 1
      for (const k of ['armour', 'gem', 'augment', 'map']) if (i[k]) o[k] = i[k]
      // The game's own picture for an item with no CDN art (build-poe2-game-art.mjs).
      if (o.icon === '%NOT_FOUND%' && i.localArt) o.localArt = i.localArt
      return o
    })
}

/**
 * Whether a non-gem line names an item the game and the trade site have both
 * dropped (finishItems). Null when the names aren't all known (a test, an
 * offline run without them): nothing is marked then.
 * @param {{ gameBases?: Set<string>, gameUniques?: Set<string>, tradeTypes?: Set<string>, tradeUniques?: Set<string>, staticTexts?: Set<string> } | undefined} names
 */
export function itemGone (names) {
  if (!names?.gameBases?.size || !names.gameUniques?.size || !names.tradeTypes?.size || !names.tradeUniques?.size) return null
  return i => {
    if (i.namespace === 'UNIQUE') return i.name === 'INCOMPLETE' || (!names.gameUniques.has(i.name) && !names.tradeUniques.has(i.name))
    if (i.namespace === 'ITEM') return !names.gameBases.has(i.name) && !names.tradeTypes.has(i.name) && !names.staticTexts?.has(i.name)
    return false
  }
}

const byNamespaceName = (a, b) => a.namespace < b.namespace ? -1 : a.namespace > b.namespace ? 1 : a.refName < b.refName ? -1 : a.refName > b.refName ? 1 : 0

/**
 * The last pass over the built lines, in the build's order:
 * - A line that repeats another exactly goes. Placeholders ("INCOMPLETE"
 *   uniques, "[DNT]" items) stay: the trade site lists them and the trade sync
 *   checks the file against it; player-facing lists leave them out.
 * - A base or gem a patch renamed takes its old name's art while it has none:
 *   no export carries art, and the old name's is the same picture. A new name
 *   that several old ones with different art became gets none.
 * - Uniques the wiki lists as in the game, on a base we have, that the trade
 *   site doesn't list yet (1.0 brought back Kaom's Roots, Windripper...): a
 *   line so a copy reads, with its base's tags and size; no art yet.
 * - A gem neither the game's gem table (gem-levels.json) nor the trade site
 *   has is marked `gone`: 1.0 removed it (Rapid Attacks III, Ambush), and the
 *   trade sync only ever adds lines. Its line stays so an old copy still
 *   reads; Ctrl+Space leaves it out. A gem either one has loses the mark.
 * - So is any other item line the game and the trade site have both dropped
 *   (`names`): a base under its pre-1.0 name (Steeltoe Boots, now Studded
 *   Boots), a unique under its old or internal name (Kingsguard, shown as The
 *   Biting Gale) or one the wiki has wrong (Vow of Noama), and the trade site's
 *   "INCOMPLETE" placeholder uniques. Old copies still read; lists and searches
 *   (ITEMS_ITERATOR) leave them out. A gone line's trade tag the exchange no
 *   longer lists goes with it (Legacy of Horns of Bynden).
 * - A flask or charm the game has (item-text.json's flasks, from its Flasks
 *   table) that the trade site doesn't list yet (1.0's Cleansing Charm): a
 *   base line with the tags of its kind's other bases, so it has a tooltip,
 *   a Loot row and (build-poe2-game-art.mjs) art.
 * @param items the built lines
 * @param opts { renamed: old name -> new name (filter-names.json), wikiUniques: uniques.json's uniques,
 *   gems: { game: Set of names, trade: Set of names }, flasks: item-text.json's flasks,
 *   names: { gameBases, gameUniques (poe2-unique-names.json), tradeTypes, tradeUniques, staticTexts, staticIds: Sets } }
 */
export function finishItems (items, { renamed = {}, wikiUniques = {}, gems, flasks = {}, names } = {}) {
  const seenLines = new Set()
  const out = []
  const gone = i => !!(gems?.game.size && gems.trade.size && !gems.game.has(i.name) && !gems.trade.has(i.name))
  const lineGone = itemGone(names)
  for (let i of items) {
    if (i.namespace === 'GEM' && gems?.game.size && gems.trade.size) {
      const rest = { ...i }
      delete rest.gone
      i = gone(i) ? { ...rest, gone: true } : rest
    } else if (i.namespace !== 'GEM' && lineGone) {
      const rest = { ...i }
      delete rest.gone
      if (lineGone(i)) {
        if (rest.tradeTag && names.staticIds?.size && !names.staticIds.has(rest.tradeTag)) delete rest.tradeTag
        i = { ...rest, gone: true }
      } else i = rest
    }
    const line = JSON.stringify(i)
    if (seenLines.has(line)) continue
    seenLines.add(line)
    out.push(i)
  }

  const art = (i) => i.icon && i.icon !== '%NOT_FOUND%' ? i.icon : null
  const oldArt = new Map()
  for (const i of out) {
    const to = renamed[i.name]
    if (to == null || i.namespace === 'UNIQUE' || !art(i)) continue
    const key = `${i.namespace}|${to}`
    if (!oldArt.has(key)) oldArt.set(key, new Set())
    oldArt.get(key).add(art(i))
  }
  const filled = out.map(i => {
    const icons = oldArt.get(`${i.namespace}|${i.name}`)
    return !art(i) && icons?.size === 1 ? { ...i, icon: [...icons][0] } : i
  })

  const uniques = new Set(filled.filter(i => i.namespace === 'UNIQUE').map(i => i.refName))
  const bases = new Map()
  for (const i of filled) if (i.namespace === 'ITEM') bases.set(i.refName, [...bases.get(i.refName) ?? [], i])
  const added = []
  for (const [name, u] of Object.entries(wikiUniques)) {
    const lines = bases.get(u.base)
    // Not a name the game has (the wiki's "Vow of Noama"): no line.
    if (u.removed || uniques.has(name) || !lines || (names?.gameUniques?.size && !names.gameUniques.has(name))) continue
    added.push({
      name,
      refName: name,
      namespace: 'UNIQUE',
      unique: { base: u.base },
      icon: '%NOT_FOUND%',
      tags: [...new Set(lines.flatMap(l => l.tags ?? []))],
      w: lines[0].w ?? 1,
      h: lines[0].h ?? 1
    })
  }
  // A flask kind's tags, from a base of that kind the file has.
  const KIND_TAG = { life: 'life_flask', mana: 'mana_flask', charm: 'utility_flask' }
  const kindTags = (f) => [...bases.values()].flat().find(l => l.craftable?.category === f.category && l.tags?.includes(KIND_TAG[f.kind]))?.tags
  for (const [name, f] of Object.entries(flasks)) {
    const tags = kindTags(f)
    if (bases.has(name) || !tags) continue
    added.push({ name, refName: name, namespace: 'ITEM', icon: '%NOT_FOUND%', tags, craftable: { category: f.category }, w: f.w ?? 1, h: f.h ?? 1 })
  }
  return added.length ? [...filled, ...added].sort(byNamespaceName) : filled
}

const CDN = 'https://web.poecdn.com'

/**
 * A PoE 2 picture's url on GGG's CDN, or null: the CDN's gen/image urls carry
 * a base64 JSON part naming the game ("realm":"poe2") and a hash we can't
 * work out, so only urls someone lists are usable. A path ("/gen/image/...",
 * as the exchange lists give it) gets the host.
 */
export function poe2IconUrl (src) {
  if (typeof src !== 'string') return null
  const url = src.startsWith('/gen/image/') ? CDN + src : src
  const m = /^https:\/\/web\.poecdn\.com\/gen\/image\/([\w-]+)\/[0-9a-f]+\/[\w.%-]+\.png$/.exec(url)
  if (!m) return null
  try {
    const o = JSON.parse(Buffer.from(m[1], 'base64url').toString('utf8'))?.[2]
    return o?.realm === 'poe2' && typeof o.f === 'string' ? url : null
  } catch {
    return null
  }
}

/**
 * Pictures from where PoE 2 items get listed: poe.ninja's exchange replies
 * (each item's image), its unique replies (each row's icon, by name and base)
 * and the trade site's bulk exchange list (data/static).
 * @param src { exchange: poe.ninja exchange replies, items: its unique replies, tradeStatic: [[group, id, text, image?]] }
 * @returns [{ name, base?, unique, url }]
 */
export function listedArt ({ exchange = [], items = [], tradeStatic = [] } = {}) {
  const out = []
  for (const reply of exchange) {
    for (const i of [...reply?.core?.items ?? [], ...reply?.items ?? []]) {
      const url = poe2IconUrl(i?.image)
      if (i?.name && url) out.push({ name: i.name, unique: false, url })
    }
  }
  for (const reply of items) {
    for (const l of reply?.lines ?? []) {
      const url = poe2IconUrl(l?.icon)
      if (l?.name && url) out.push({ name: l.name, ...(l.baseType ? { base: l.baseType } : {}), unique: true, url })
    }
  }
  for (const [, , text, image] of tradeStatic) {
    const url = poe2IconUrl(image)
    if (text && url) out.push({ name: text, unique: false, url })
  }
  return out
}

/**
 * Lines with no art take a listed picture: a unique by its name (and base,
 * when the row names one), a base, gem or currency by its name. Art a line
 * has is never replaced. A name listed with two different pictures gets none.
 * @returns { lines, filled: ["GEM|Name", ...] }
 */
export function fillListedArt (lines, art) {
  const pick = new Map()
  const add = (key, url) => pick.set(key, pick.has(key) && pick.get(key) !== url ? null : url)
  for (const a of art) {
    if (a.unique) {
      add(`UNIQUE|${a.name}|${a.base ?? ''}`, a.url)
      add(`UNIQUE|${a.name}|`, a.url)
    } else add(`ITEM|${a.name}`, a.url)
  }
  const filled = []
  const out = lines.map(i => {
    if (i.icon && i.icon !== '%NOT_FOUND%') return i
    const url = i.namespace === 'UNIQUE'
      ? pick.get(`UNIQUE|${i.refName}|${i.unique?.base ?? ''}`) ?? pick.get(`UNIQUE|${i.name}|${i.unique?.base ?? ''}`) ?? pick.get(`UNIQUE|${i.refName}|`)
      : pick.get(`ITEM|${i.refName}`)
    if (!url) return i
    filled.push(`${i.namespace}|${i.name}`)
    return { ...i, icon: url }
  })
  return { lines: out, filled }
}

/** A rune, soul core or talisman's lines, by the item classes they apply to. */
export function augmentOf (aug, stats, statHashes) {
  if (!aug) return []
  const byId = new Map()
  const byHash = new Map()
  for (const s of stats ?? []) {
    if (s.id && !byId.has(s.id)) byId.set(s.id, s)
    // Rune lines search by their rune.stat_<hash> id.
    for (const id of s.trade?.ids?.rune ?? []) {
      const h = Number(id.split('_').pop())
      if (!byHash.has(h)) byHash.set(h, s)
    }
  }
  const out = []
  for (const [cat, c] of Object.entries(aug.categories ?? {})) {
    const classes = AUGMENT_CLASSES[cat] ?? [cat]
    // Bonded lines (an extra line while the rune sits in a bonded socket) are
    // left out: nothing shows them yet.
    for (const [kind, bound] of [['stats', false]]) {
      const ids = (c[kind] ?? []).map(s => s.id)
      const texts = c[kind === 'stats' ? 'stat_text' : 'bonded_stat_text'] ?? []
      // One line per stat the game reads, numbers from its text.
      const seen = new Set()
      for (const id of ids) {
        const stat = byHash.get(statHashes?.get(id)) ?? byId.get(id)
        if (!stat || seen.has(stat.ref)) continue
        seen.add(stat.ref)
        const string = firstPlain(stat.matchers)
        // The game's text can be any of the stat's wordings: "25% reduced
        // Spirit" is "#% increased Spirit" at -25, as the app writes it back.
        let values = []
        for (const m of stat.matchers) {
          const re = new RegExp('^' + m.string.split('#').map(escapeRe).join('([-+]?[\\d.]+)') + '$')
          const hit = texts.map(t => re.exec(plain(t))).find(Boolean)
          if (!hit) continue
          // A wording with its number in words ("fire an additional Arrow") holds it as its value.
          const nums = hit.length > 1 ? hit.slice(1).map(Number) : m.value !== undefined ? [m.value] : []
          values = nums.map(v => m.negate ? -v : v)
          break
        }
        out.push({ categories: classes, string, values, tradeId: stat.trade.ids.rune ?? null, socketBound: bound })
      }
    }
  }
  return out
}

const escapeRe = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

function firstPlain (matchers) {
  const sorted = [...matchers].sort((a, b) => a.string.length - b.string.length)
  return (sorted.find(m => !m.negate && !m.value) ?? sorted.find(m => !m.value) ?? sorted[0]).string
}
