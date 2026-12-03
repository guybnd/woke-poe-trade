// PoE 2's gem and stackable item text from the game's tables, in the shape
// of public/data/poe2/item-text.json (renderer/scripts/build-poe2-item-text.mjs
// writes it; Ctrl+Space cards read it through src/assets/data/poe2/wiki.ts).
//
//   gems['Fireball'] -> { class: 'active', tags: ['Spell', ...], attr: 'intelligence',
//     tier: 3, level: 1, text: 'Launch a large ball of Fire ...' }
//   stackables['Exalted Orb'] -> { class: 'StackableCurrency',
//     text: 'Augments a Rare item ...', help: 'Right click this item ...' }
//
// What the game's tables don't hold (a tablet's stat lines, a rune's augment
// lines, an essence's outcomes after its description) the build carries over
// from the file it replaces: see mergeItemText.

const GEM_CLASS = { 'Active Skill Gem': 'active', 'Support Skill Gem': 'support', 'Meta Skill Gem': 'meta' }
const ATTR = { 1: 'strength', 2: 'dexterity', 3: 'intelligence' }

// Stackable classes Ctrl+Space describes (the same list the wiki build reads).
export const STACKABLE_CLASSES = [
  'StackableCurrency', 'Omen', 'SoulCore', 'MapFragment', 'PinnacleKeyStackable', 'Breachstone',
  'VaultKey', 'UltimatumKey', 'ItemisedSanctum', 'TowerAugmentation', 'IncubatorStackable',
  'ExpeditionLogbook', 'BrequelFruit', 'UncutSkillGemStackable', 'UncutSupportGemStackable',
  'UncutReservationGemStackable', 'TrapTool'
]

// The game's markup as plain text: "[ItemRarity|Rare]" -> "Rare", "[Fire]" ->
// "Fire", "<colour:x>{text}" -> "text"; line breaks only wrap the text box.
export function plain (s) {
  return String(s ?? '')
    .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2')
    .replace(/\[([^\]]+)\]/g, '$1')
    .replace(/<[^>]*>\{([^}]*)\}/g, '$1')
    .replace(/\s+/g, ' ')
    .trim()
}

const sortKeys = (o) => Object.fromEntries(Object.entries(o).sort(([x], [y]) => x < y ? -1 : x > y ? 1 : 0))
const hidden = (name) => !name || /^\[/.test(name)

/** @param game openGame('poe2') */
export async function poe2ItemText (game) {
  if (game.game !== 'poe2') throw new Error('poe2ItemText: PoE 2 only')
  const [skillGems, gemEffects, gemTags, effects, active, bases, classes, currency] = await Promise.all([
    game.table('SkillGems', ['BaseItemType', 'GemEffects', 'GemType', 'GemColour', 'CraftingLevel', 'MinLevelReq']),
    game.table('GemEffects', ['GrantedEffect', 'SupportText', 'GemTags']),
    game.table('GemTags', ['Name']),
    game.table('GrantedEffects', ['ActiveSkill', 'IsSupport']),
    game.table('ActiveSkills', ['Description']),
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClass']),
    game.table('ItemClasses', ['Id']),
    game.table('CurrencyItems', ['BaseItemType', 'Description', 'Directions'])
  ])

  const gems = {}
  // Item-granted copies of a gem (a unique's own skill) share its name: the
  // real gem, with a tier and an attribute, wins.
  const score = (r) => (r.tier ? 2 : 0) + (r.attr ? 1 : 0)
  for (const g of skillGems) {
    const base = bases[g.BaseItemType]
    const cls = GEM_CLASS[classes[base?.ItemClass]?.Id]
    if (!cls || hidden(base.Name)) continue
    const effect = gemEffects[g.GemEffects?.[0]]
    const granted = effects[effect?.GrantedEffect]
    const row = { class: cls }
    const tags = (effect?.GemTags ?? []).map(t => plain(gemTags[t]?.Name)).filter(Boolean)
    if (tags.length) row.tags = tags
    if (ATTR[g.GemColour]) row.attr = ATTR[g.GemColour]
    if (g.CraftingLevel > 0) row.tier = g.CraftingLevel
    // A support (a lineage one at 65) needs its level to equip; a skill gem
    // asks for none at level 1.
    row.level = g.GemType === 1 && g.MinLevelReq > 0 ? g.MinLevelReq : 1
    const text = plain(granted?.IsSupport ? effect.SupportText : active[granted?.ActiveSkill]?.Description)
    if (text) row.text = text
    if (gems[base.Name] && score(gems[base.Name]) >= score(row)) continue
    gems[base.Name] = row
  }

  const stackable = new Set(STACKABLE_CLASSES)
  const currencyOf = new Map(currency.map(c => [c.BaseItemType, c]))
  const stackables = {}
  for (const b of bases) {
    const cls = classes[b.ItemClass]?.Id
    if (!stackable.has(cls) || hidden(b.Name) || stackables[b.Name]) continue
    const c = currencyOf.get(b._index)
    const row = { class: cls }
    const description = plain(c?.Description)
    const directions = plain(c?.Directions)
    // A rune or soul core's description is how it's used ("Place into an
    // empty Augment Socket..."), as the wiki keeps it.
    if (cls === 'SoulCore') { if (description) row.help = description } else {
      if (description) row.text = description
      if (directions) row.help = directions
    }
    stackables[b.Name] = row
  }
  return { gems: sortKeys(gems), stackables: sortKeys(stackables) }
}

/**
 * The game's rows, with what only the old file has kept: fields the game
 * doesn't give (stats, augment, help), and a text that is the game's text
 * with more after it (an essence's outcomes).
 *
 * The game's tables still hold PoE 1 items PoE 2 never drops (Fossils,
 * Incubators): a name new to the file is added only when `known` (the app's
 * PoE 2 item list) has it. A name the game's tables don't have under it ("Uncut
 * Skill Gem" is "Uncut Skill Gem (Level 1)" there) keeps its old row, listed
 * in `kept`.
 */
export function mergeItemText (game, old, known) {
  const kept = []
  // The game reworded a text the old file had more lines after (an essence's
  // outcomes): those lines are gone, listed so the wiki build can bring them back.
  const reworded = []
  const out = {}
  for (const kind of ['gems', 'stackables']) {
    const rows = {}
    for (const [name, row] of Object.entries(game[kind])) {
      const prev = old?.[kind]?.[name]
      if (!prev) { if (!known || known.has(name)) rows[name] = row; continue }
      const merged = { ...prev, ...row }
      if (row.text && prev.text && prev.text.length > row.text.length) {
        if (prev.text.startsWith(row.text)) merged.text = prev.text
        else reworded.push(`${kind}: ${name}`)
      }
      // Keep the old file's key order, so a diff shows only real changes.
      rows[name] = Object.fromEntries([...new Set([...Object.keys(prev), ...Object.keys(row)])].map(k => [k, merged[k]]))
    }
    for (const [name, row] of Object.entries(old?.[kind] ?? {})) if (!rows[name]) { rows[name] = row; kept.push(`${kind}: ${name}`) }
    out[kind] = sortKeys(rows)
  }
  return { ...out, kept, reworded }
}
