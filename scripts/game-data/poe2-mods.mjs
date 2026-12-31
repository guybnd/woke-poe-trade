// PoE 2's item mods, bases and essences from the game's own tables, for the
// PoE 2 mod tier build (renderer/scripts/build-poe2-mod-tiers.mjs).
//
//   const raw = await poe2Mods(await openGame('poe2'))
//   raw.mods.IncreasedLife3 -> { id, domain: 1, gen: 1, level: 16, name: 'Sanguine',
//     families: ['IncreasedLife'], stats: [{ id, min, max }], spawn: [{ tag, weight }], tags: ['life'], essenceOnly, radius? }
//   radius: a Time-Lost jewel mod's 'small' or 'notable' passives in radius.
//   raw.turns: [fire, cold, lightning, chaos] mod ids, one mod in each element (null: none), for Aldur's runes
//   raw.radiusWording.notable -> 'Notable Passive Skills in Radius also grant {0}'
//
// PoE 2's spawn weights are placeholders: GGG ships 1 for "can roll here" and
// 0 for "can't", so they say where a mod rolls, not how often.
import { parseStatDescriptions } from './stat-descriptions.mjs'

// Mods.RadiusJewelType: which passives in a Time-Lost jewel's radius the mod
// adds its stats to (3: neither, an ordinary mod).
const RADIUS = { 1: 'small', 2: 'notable' }

// "[SmallPassive|Small Passive]" -> "Small Passive": the game's markup, as shown.
export const unmark = s => s.replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2').replace(/\[([^\]]+)\]/g, '$1')

// Mods.GenerationType numbers (the same as PoE 1's).
/**
 * A mod domain's number, read from a mod known to be in it: the numbers move when a patch adds
 * domains (1.0 put two before Expedition relics, moving it from 29 to 31 and tablets from 34 to 36).
 * @param mods rows with Id and Domain
 */
export function domainOf (mods, id) {
  const mod = mods.find(m => (m.Id ?? m.id) === id)
  const domain = mod?.Domain ?? mod?.domain
  // A guessed number would quietly read another domain's mods once a patch moves them.
  if (domain == null) throw new Error(`no mod ${id} to find its domain by: pick another mod of that domain`)
  return domain
}

export const PREFIX = 1
export const SUFFIX = 2

/** @param game openGame('poe2') */
export async function poe2Mods (game) {
  if (game.game !== 'poe2') throw new Error('poe2Mods: PoE 2 only')
  const [mods, stats, tags, families, bases, classes, essences, essenceMods, essenceTargets, clientStrings, needs, conversions, statText] = await Promise.all([
    game.table('Mods', ['Id', 'Level', 'Domain', 'Name', 'GenerationType', 'Families', 'SpawnWeight_Tags', 'SpawnWeight_Values', 'IsUnscalable', 'RadiusJewelType', 'ImplicitTags',
      ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(k => [`Stat${k}`, `Stat${k}Value`])]),
    game.table('Stats', ['Id']),
    game.table('Tags', ['Id']),
    game.table('ModFamily', ['Id']),
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClass', 'Tags', 'ModDomain', 'InheritsFrom']),
    game.table('ItemClasses', ['Id']),
    game.table('Essences', ['BaseItemType']),
    game.table('EssenceMods', ['Essence', 'TargetItemCategory', 'Mod', 'DisplayMod', 'Text', 'OutcomeMods']),
    game.table('EssenceTargetItemCategories', ['Id', 'ItemClasses']),
    game.table('ClientStrings', ['Id', 'Text']),
    game.table('AttributeRequirements', ['BaseItemType', 'ReqStr', 'ReqDex', 'ReqInt']),
    // What Aldur's runes turn a mod into, by element. No community name for it: found by the mods it points at.
    game.table('Expedition2ElementalModConversions', ['Fire', 'Cold', 'Lightning', 'Chaos']),
    game.text('data/statdescriptions/stat_descriptions.csd')
  ])

  const outMods = {}
  for (const m of mods) {
    const modStats = []
    for (let k = 1; k <= 8; k++) {
      const key = m[`Stat${k}`]
      if (key == null) continue
      const [min, max] = m[`Stat${k}Value`]
      modStats.push({ id: stats[key].Id, min, max })
    }
    outMods[m.Id] = {
      id: m.Id,
      domain: m.Domain,
      gen: m.GenerationType,
      level: m.Level,
      name: m.Name,
      families: (m.Families ?? []).map(k => families[k].Id),
      stats: modStats,
      spawn: (m.SpawnWeight_Tags ?? []).map((k, i) => ({ tag: tags[k].Id, weight: m.SpawnWeight_Values[i] })),
      // What the game counts it as ("mana", "attack"): the types a catalyst's quality goes by.
      tags: (m.ImplicitTags ?? []).map(k => tags[k].Id),
      // dat-schema called this IsEssenceOnlyModifier before 1.0 (the same column).
      essenceOnly: Boolean(m.IsUnscalable),
      ...(RADIUS[m.RadiusJewelType] ? { radius: RADIUS[m.RadiusJewelType] } : {})
    }
  }

  // A base's tags: its own, then every tag its item files inherit
  // ("body_armour" from AbstractBodyArmour.it), less any "remove_tag".
  const inherited = new Map()
  async function itTags (p) {
    if (!p) return []
    if (inherited.has(p)) return inherited.get(p)
    const job = (async () => {
      let text
      // Only "no such file" means no tags; a failed download must stop the build.
      try { text = await game.text(`${p}.it`) } catch (e) { if (e?.name === 'NoFileInfoError') return []; throw e }
      const parent = /^extends\s+"([^"]+)"/m.exec(text)?.[1]
      const own = [...text.matchAll(/^\s*tag\s*=\s*"([^"]+)"/gm)].map(m => m[1])
      const removed = new Set([...text.matchAll(/^\s*remove_tag\s*=\s*"([^"]+)"/gm)].map(m => m[1]))
      const parentTags = parent && parent !== 'nothing' ? await itTags(parent) : []
      return [...own, ...parentTags.filter(t => !removed.has(t))]
    })()
    inherited.set(p, job)
    return job
  }
  const needOf = new Map(needs.map(n => [n.BaseItemType, [n.ReqStr, n.ReqDex, n.ReqInt]]))
  const baseItems = []
  for (const b of bases) {
    // Placeholders ("[DNT] ...", "[UNUSED]") never drop.
    if (!b.Name || /^\[/.test(b.Name)) continue
    baseItems.push({
      id: b.Id,
      name: b.Name,
      cls: classes[b.ItemClass]?.Id ?? '',
      domain: b.ModDomain,
      // Str, Dex and Int it asks for (which mods of those it's likelier to roll).
      needs: needOf.get(b._index) ?? [0, 0, 0],
      tags: [...new Set([...(b.Tags ?? []).map(k => tags[k].Id), ...await itTags(b.InheritsFrom)])]
    })
  }

  // Which mod each essence gives on which item classes. mod: the mod it adds
  // (for one that adds one of several, the first); outcomes: all of them.
  // display: a mod whose wording the game shows instead ("+# to Strength,
  // Dexterity or Intelligence"); text: a line shown instead of any mod's
  // ("Mark of the Abyssal Lord").
  const essenceList = essenceMods.map(e => ({
    essence: bases[essences[e.Essence].BaseItemType].Name,
    classes: (essenceTargets[e.TargetItemCategory]?.ItemClasses ?? []).map(k => classes[k].Id),
    mod: mods[e.Mod ?? e.OutcomeMods?.[0]]?.Id,
    // Every mod it may add (Essence of the Abyss: a prefix or a suffix, 50/50).
    ...(e.OutcomeMods?.length ? { outcomes: e.OutcomeMods.map(k => mods[k]?.Id).filter(Boolean) } : {}),
    ...(e.DisplayMod != null ? { display: mods[e.DisplayMod].Id } : {}),
    ...(e.Text ? { text: unmark(e.Text) } : {})
  })).filter(e => e.mod)

  // How the game words a radius mod's line.
  const cs = id => {
    const t = clientStrings.find(c => c.Id === id)?.Text
    if (!t) throw new Error(`ClientStrings has no ${id}`)
    return unmark(t)
  }
  const radiusWording = { small: cs('ModStatJewelAddToSmall'), notable: cs('ModStatJewelAddToNotable') }

  const turns = conversions.map(c => [c.Fire, c.Cold, c.Lightning, c.Chaos].map(k => mods[k]?.Id ?? null))

  return { mods: outMods, bases: baseItems, essences: essenceList, turns, radiusWording, stat_translations: parseStatDescriptions(statText) }
}
