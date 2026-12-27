// An item's mods, and the lines some items have in their place: a logbook's
// areas, a mercenary's skills, a temple's rooms.
import { CLIENT_STRINGS as _$, isPoe2Data, ITEM_BY_REF, ITEM_BY_TRANSLATED, STAT_BY_MATCH_STR, StatBetter } from '@/assets/data'
import type { Stat, StatMatcher } from '@/assets/data'
import { ItemCategory, JEWELLERY } from './meta'
import { ModifierMechanic, ModifierType, sumStatsByModType } from './modifiers'
import { ENCHANT_LINE, groupLinesByMod, IMPLICIT_LINE, isModInfoLine, parseModInfoLine, parseModType, SCOURGE_LINE } from './advanced-mod-desc'
import type { ModifierInfo, ParsedModifier } from './advanced-mod-desc'
import { readStatLines, tryParseTranslation, type ParsedStat } from './stat-translations'
import { IncursionRoom, ItemRarity } from './ParsedItem'
import { labelled, leadingInt, readLabels, readMemoryStrands } from './number-steps'
import type { ItemStep, ParserState, SectionStep } from './steps'

const isNamed = (refName: string) => (item: ParserState) => item.info.refName === refName

// ---------------------------------------------------------------- lines that are a stat as they stand

const asStat = (found: { stat: Stat, matcher: StatMatcher }): ParsedStat => ({ stat: found.stat, translation: found.matcher })
const oneStatMod = (type: ModifierType, stat: ParsedStat): ParsedModifier => ({ info: { tags: [], type }, stats: [stat] })
const pseudoStat = (line: string, category?: ItemCategory) =>
  tryParseTranslation({ string: line, unscalable: true }, ModifierType.Pseudo, category)

// ---------------------------------------------------------------- mods

export function readMod (lines: string[], item: ParserState, info: ModifierInfo) {
  const mod: ParsedModifier = { info, stats: [] }
  item.newMods.push(mod)

  if (info.type === ModifierType.Veiled) {
    // It is its name ("Catarina's Veiled"). An unrevealed mod with no name in
    // its header still takes its side's slot, with no stats. PoE 2's names say
    // nothing ("of the Veil").
    if (!info.name || isPoe2Data()) return
    const found = STAT_BY_MATCH_STR(info.name)
    if (found) mod.stats.push(asStat(found))
    else item.unknownModifiers.push({ text: info.name, type: info.type })
    return
  }

  const unread = readStatLines(lines, line => {
    const stat = tryParseTranslation(line, info.type, item.category)
    if (stat) mod.stats.push(stat)
    return stat !== undefined
  })
  const { type, mechanic } = info
  item.unknownModifiers.push(...unread.map(text => mechanic ? { text, type, mechanic } : { text, type }))
}

// The advanced copy heads each mod; the plain one marks enchants and scourge
// mods at the end of their lines (its other mods look like any text, and
// aren't read). Up to four sections: enchant, scourge, implicit, explicit.
export const mods: SectionStep = {
  when: item => item.rarity !== undefined,
  times: 4,
  read (section, item) {
    const telling = section.find(line => isModInfoLine(line) || line.endsWith(ENCHANT_LINE) || line.endsWith(SCOURGE_LINE))
    if (telling === undefined) return false

    if (!isModInfoLine(telling)) {
      const { modType, lines } = parseModType(section)
      readMod(lines, item, { type: modType, tags: [] })
      return true
    }
    for (const { modLine, statLines } of groupLinesByMod(section)) {
      const info = parseModInfoLine(modLine)
      if (statLines[0] === _$.VEILED_PREFIX || statLines[0] === _$.VEILED_SUFFIX) {
        info.type = ModifierType.Veiled
        item.isVeiled = true
      }
      readMod(statLines, item, info)
    }
    return true
  }
}

// Only corruption can add a corruption implicit, so an item that has one is
// corrupted even when its "Corrupted" line was not recognised.
export const corruptedByImplicit: ItemStep = item => {
  item.isCorrupted ||= item.newMods.some(mod => mod.info.mechanic === ModifierMechanic.Corruption)
}

export const synthesisImplicits: ItemStep = item => {
  if (!item.isSynthesised) return
  for (const { info } of item.newMods) {
    if (info.type === ModifierType.Implicit) info.mechanic ??= ModifierMechanic.Synthesised
  }
}

// A roll outside its range needn't be legacy: a Vaal Orb rerolls a unique's
// mods past it, and a Reflecting Mist doubles a ring's or amulet's.
export const outOfRangeRolls: ItemStep = item => {
  const reflected = item.isMirrored && (item.category === ItemCategory.Ring || item.category === ItemCategory.Amulet)
  const cause = item.rarity === ItemRarity.Unique && item.isCorrupted
    ? 'volatile'
    : item.rarity === ItemRarity.Rare && reflected ? 'reflecting' : undefined
  if (!cause) return
  for (const { roll } of item.newMods.flatMap(mod => mod.stats)) {
    if (roll?.generation === 'legacy' && !roll.unscalable) roll.generation = cause
  }
}

export const totals: ItemStep = item => {
  item.statsByType = sumStatsByModType(item.newMods)
}

export const fracturedByMod: ItemStep = item => {
  if (item.newMods.some(mod => mod.info.type === ModifierType.Fractured)) item.isFractured = true
}

// ---------------------------------------------------------------- mods of some items

// "Quality (Attribute Modifiers): +20% (augmented)" is a stat of its own.
const AUGMENTED = ' (augmented)'
export const accessory: SectionStep = {
  when: item => JEWELLERY.has(item.category!) || item.category === ItemCategory.Quiver,
  read (section, item) {
    let found = false
    for (const line of section) {
      const stat = line.endsWith(AUGMENTED) ? pseudoStat(line.slice(0, -AUGMENTED.length)) : undefined
      if (!stat?.stat.jewelleryQuality) continue
      item.quality = stat.roll!.value
      item.newMods.push(oneStatMod(ModifierType.Pseudo, stat))
      found = true
    }
    return readMemoryStrands(section, item) || found
  }
}

export const imbuedGem: SectionStep = {
  when: item => item.category === ItemCategory.Gem,
  read (section, item) {
    const support = section.length === 1 ? STAT_BY_MATCH_STR(section[0]) : undefined
    if (!support) return false
    item.newMods.push(oneStatMod(ModifierType.Imbued, asStat(support)))
    item.imbuedGem = true
    return true
  }
}

export const filledCoffin: SectionStep = {
  when: isNamed('Filled Coffin'),
  read (section, item) {
    if (!section.some(line => line.endsWith(IMPLICIT_LINE))) return false
    readMod(parseModType(section).lines, item, { type: ModifierType.Necropolis, tags: [] })
    return true
  }
}

// An area's name, its faction, then its mods. Up to three areas.
export const logbookAreas: SectionStep = {
  when: isNamed('Expedition Logbook'),
  times: 3,
  read (section, item) {
    const faction = section.length >= 3 ? STAT_BY_MATCH_STR(section[1]) : undefined
    if (!faction?.stat.ref.startsWith('Has Logbook Faction:')) return false

    const { modType, lines } = parseModType(section.slice(2))
    // The rest rolls; only "Area contains an Expedition Boss (#)" is searched.
    const bosses = lines.flatMap(line => STAT_BY_MATCH_STR(line) ?? [])
      .filter(found => found.stat.better === StatBetter.NotComparable)
    item.logbookAreaMods ??= []
    item.logbookAreaMods.push([
      oneStatMod(ModifierType.Pseudo, asStat(faction)),
      ...bosses.map(found => oneStatMod(modType, asStat(found)))
    ])
    return true
  }
}

export const mercenary: SectionStep = {
  when: isNamed('Mercenary Warrant'),
  read (section, item) {
    readLabels(section, [
      [_$.MERCENARY_LEVEL, text => { item.itemLevel = Number(text) }],
      [_$.MERCENARY_BUILD, text => {
        const build = ITEM_BY_TRANSLATED('MERCENARY_BUILD', text)?.[0]
        if (!build) throw new Error(`Unknown mercenary build: ${text}`)
        // A build's other name points at it.
        item.mercenaryBuild = typeof build.mercenaryBuild === 'string'
          ? ITEM_BY_REF('MERCENARY_BUILD', build.mercenaryBuild)![0]
          : build
      }]
    ])
    return item.mercenaryBuild !== undefined
  }
}

// A skill and the supports it is linked to.
export const mercenarySkills: SectionStep = {
  when: isNamed('Mercenary Warrant'),
  times: 6,
  read ([skillLine, ...supportLines], item) {
    const skill = pseudoStat(skillLine, ItemCategory.MercenaryWarrant)
    if (!skill) return false
    const group = [skill]
    for (const line of supportLines) {
      const support = pseudoStat(line, ItemCategory.MercenaryWarrant)
      if (support) group.push(support)
      // The trade site has some supports' third tier only.
      const { syntheticFamily, tier } = support?.stat.mercenary ?? {}
      if (!support || (syntheticFamily && tier !== 3)) {
        item.unknownModifiers.push({ text: `${line} [${skillLine}]`, type: ModifierType.Pseudo })
      }
    }
    item.mercenarySkills ??= []
    item.mercenarySkills.push(group)
    return true
  }
}

// 3.30 renamed three Temple rooms; the trade site still lists them under
// their old names. English only, like the rest of the 3.30 fixes.
const RENAMED_ROOMS: ReadonlyArray<[now: string, before: string]> = [
  ['Cradle of Creation (', 'Throne of Atziri ('],
  ['Royal Forge (', 'Omnitect Forge ('],
  ['Grand Reactor (', 'Omnitect Reactor Plant (']
]
function oldRoomName (line: string): string {
  const renamed = RENAMED_ROOMS.find(([now]) => line.startsWith(now))
  return renamed ? renamed[1] + line.slice(renamed[0].length) : line
}

// The open rooms, then "Obstructed Rooms:" and the ones no path leads to.
export const templeRooms: SectionStep = {
  when: isNamed('Chronicle of Atzoatl'),
  read ([title, ...lines], item) {
    if (title !== _$.INCURSION_OPEN) return false
    let state = IncursionRoom.Open
    for (const line of lines) {
      if (line === _$.INCURSION_OBSTRUCTED) {
        state = IncursionRoom.Obstructed
        continue
      }
      const own = STAT_BY_MATCH_STR(line)
      const room = own ?? STAT_BY_MATCH_STR(oldRoomName(line))
      if (!room) {
        item.unknownModifiers.push({ text: line, type: ModifierType.Pseudo })
        continue
      }
      // A renamed room shows the name the copy has.
      const name = own ? own.matcher.string : line
      item.newMods.push(oneStatMod(ModifierType.Pseudo, {
        stat: room.stat,
        translation: { string: state === IncursionRoom.Open ? name : `${_$.INCURSION_OBSTRUCTED} ${name}` },
        roll: { value: state, min: state, max: state, dp: false, unscalable: true }
      }))
    }
    return true
  }
}

export const mirroredTablet: SectionStep = {
  when: isNamed('Mirrored Tablet'),
  read (section, item) {
    // Its reflections; every other section is shorter.
    if (section.length < 8) return false
    for (const line of section) {
      const stat = pseudoStat(line)
      if (stat) item.newMods.push(oneStatMod(ModifierType.Pseudo, stat))
      else item.unknownModifiers.push({ text: line, type: ModifierType.Pseudo })
    }
    return true
  }
}

// ---------------------------------------------------------------- maps and other areas

function areaNamed (name: string) {
  const area = ITEM_BY_TRANSLATED('AREA', name)
  if (!area) throw new Error(`Unknown area: ${name}`)
  return area[0]
}

const areaLabels = (item: ParserState): Parameters<typeof readLabels>[1] => [
  [_$.MAP_ITEM_QUANTITY, text => { item.areaItemQuantity = leadingInt(text) }],
  [_$.MAP_ATLAS_DROPS, text => { item.areaAtlasDrops = leadingInt(text) }],
  [_$.MAP_ITEM_RARITY, text => { item.areaItemRarity = leadingInt(text) }],
  [_$.MAP_MONSTER_PACK_SIZE, text => { item.areaPackSize = leadingInt(text) }]
]

export const map: SectionStep = {
  when: item => item.category === ItemCategory.Map,
  read (section, item) {
    let found = readLabels(section, [
      ...areaLabels(item),
      [_$.MAP_MORE_MAPS, text => { item.mapMoreMaps = leadingInt(text) }],
      [_$.MAP_MORE_THREADS, text => { item.mapMoreThreads = leadingInt(text) }],
      [_$.MAP_MORE_CURRENCY, text => { item.mapMoreCurrency = leadingInt(text) }],
      [_$.MAP_MORE_DIVINATION_CARDS, text => { item.mapMoreDivCards = leadingInt(text) }],
      [_$.MAP_AREA, text => { item.mapArea = areaNamed(text) }]
    ])
    // A Valdo map's: "Reward: Foil Headhunter".
    for (const line of section) {
      const reward = _$.MAP_COMPLETION_REWARD.exec(line)
      if (!reward) continue
      const unique = ITEM_BY_TRANSLATED('UNIQUE', reward[1])
      if (!unique) throw new Error(`Unknown unique: ${reward[1]}`)
      item.mapCompletionReward = unique[0]
      found = true
    }
    return found
  }
}

export const scryingOrb: SectionStep = {
  when: isNamed('Scrying Orb'),
  read (section, item) {
    const area = section.length === 1 ? labelled(section, _$.MAP_AREA) : undefined
    if (area === undefined) return false
    item.mapArea = areaNamed(area)
    return true
  }
}

function readAreaLevel (section: string[], item: ParserState): boolean {
  const text = labelled(section, _$.AREA_LEVEL)
  if (text !== undefined) item.areaLevel = Number(text)
  return text !== undefined
}

const AREA_LEVEL_ITEMS = new Set(['Chronicle of Atzoatl', 'Expedition Logbook', 'Mirrored Tablet', 'Forbidden Tome'])
export const areaLevel: SectionStep = {
  when: item => AREA_LEVEL_ITEMS.has(item.info.refName),
  read: readAreaLevel
}

export const chart: SectionStep = {
  when: item => item.category === ItemCategory.Chart,
  read (section, item) {
    if (!readAreaLevel(section, item)) return false
    item.mapArea = areaNamed(section[0])
    readLabels(section, [...areaLabels(item), [_$.CHART_SULPHUR, text => { item.chartSulphur = leadingInt(text) }]])
    return true
  }
}

// "Requires Lockpicking (Level 5)", "Heist Target: Golden Bust (Priceless)"
export const heistContract: SectionStep = {
  when: item => item.category === ItemCategory.HeistContract,
  read (section, item) {
    if (!readAreaLevel(section, item)) return false
    const jobs = [
      [_$.HEIST_JOB_LOCKPICKING, 'Lockpicking'],
      [_$.HEIST_JOB_BRUTEFORCE, 'Brute Force'],
      [_$.HEIST_JOB_PERCEPTION, 'Perception'],
      [_$.HEIST_JOB_DEMOLITION, 'Demolition'],
      [_$.HEIST_JOB_COUNTERTHAUMATURGY, 'Counter-Thaumaturgy'],
      [_$.HEIST_JOB_TRAPDISARMAMENT, 'Trap Disarmament'],
      [_$.HEIST_JOB_AGILITY, 'Agility'],
      [_$.HEIST_JOB_DECEPTION, 'Deception'],
      [_$.HEIST_JOB_ENGINEERING, 'Engineering']
    ] as const
    const contract: NonNullable<ParserState['heistContract']> = item.heistContract = {}
    for (const line of section) {
      const job = _$.HEIST_CONTRACT_JOB.exec(line)?.groups
      if (job) {
        contract.requiredJob = jobs.find(([name]) => name === job.job)?.[1] ?? contract.requiredJob
        contract.jobLevel = Number(job.level)
      } else if (_$.HEIST_CONTRACT_TARGET.exec(line)?.[1] === _$.HEIST_TARGET_PRICELESS) {
        contract.targetValue = 'Priceless'
      }
    }
    return true
  }
}

export const heistBlueprint: SectionStep = {
  when: item => item.category === ItemCategory.HeistBlueprint,
  read (section, item) {
    if (!readAreaLevel(section, item)) return false
    const targets = [
      [_$.HEIST_BLUEPRINT_ENCHANTS, 'Enchants'],
      [_$.HEIST_BLUEPRINT_GEMS, 'Gems'],
      [_$.HEIST_BLUEPRINT_REPLICAS, 'Replicas'],
      [_$.HEIST_BLUEPRINT_TRINKETS, 'Trinkets']
    ] as const
    const blueprint: NonNullable<ParserState['heistBlueprint']> = item.heistBlueprint = {}
    readLabels(section, [
      [_$.HEIST_BLUEPRINT_TARGET, text => { blueprint.target = targets.find(([name]) => name === text)?.[1] ?? blueprint.target }],
      [_$.HEIST_WINGS_REVEALED, text => { [blueprint.wingsRevealed, blueprint.wingsTotal] = text.split('/').map(leadingInt) }]
    ])
    return true
  }
}
