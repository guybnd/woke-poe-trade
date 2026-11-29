// PoE 2's item reader (WOKEPOET-731): PoE 1's step list (Parser.ts) with the
// steps PoE 2's copy text breaks swapped out, PoE 1-only steps dropped, and
// PoE 2-only steps added. Nothing here changes a PoE 1 step: a shared step that
// needs to work differently gets its own PoE 2 copy in this folder.
// Loaded only when the overlay runs for PoE 2 (web/woke/game.ts).
import { CLIENT_STRINGS as _$ } from '@/assets/data'
import { ItemCategory } from '../meta'
import { POE1_STEPS, STEP, type GameReader, type ParserFn, type ParserState, type ParserStep, type VirtualParserFn } from '../Parser'

const stepFn = (s: ParserStep): ParserFn | VirtualParserFn => typeof s === 'object' ? s.virtual : s

// ---------------------------------------------------------------- text pass

// Without the advanced mod view, PoE 2 marks a mod's kind at the end of its
// line. The (rune) lines get their own section and step; these two are read
// as the mods they are, and the item's flags come from elsewhere ("Fractured
// Item", the Desecrated header).
const LINE_MARKS = [' (desecrated)', ' (fractured)']

export function prepare (sections: string[][]) {
  for (const section of sections) {
    for (let i = 0; i < section.length; i++) {
      const mark = LINE_MARKS.find(m => section[i].endsWith(m))
      if (mark) section[i] = section[i].slice(0, -mark.length)
    }
  }
}

// ---------------------------------------------------------------- steps

// "Waystone (Tier 14)" is the base's own name in PoE 2's data, so the tier is
// read without taking it off the base (PoE 1's step strips "(Tier 14)").
const WAYSTONE_TIER = /\(Tier (\d+)\)$/
export function parseWaystoneTier (item: ParserState) {
  const m = WAYSTONE_TIER.exec(item.baseType ?? item.name)
  if (m) item.mapTier = Number(m[1])
}

// PoE 2's data names some classes its own way; ours where they mean the same.
export const CATEGORY_NAMES: Record<string, ItemCategory> = {
  'One Hand Mace': ItemCategory.OneHandedMace,
  'Two Hand Mace': ItemCategory.TwoHandedMace,
  'One Hand Sword': ItemCategory.OneHandedSword,
  'Two Hand Sword': ItemCategory.TwoHandedSword,
  'One Hand Axe': ItemCategory.OneHandedAxe,
  'Two Hand Axe': ItemCategory.TwoHandedAxe,
  'Active Skill Gem': ItemCategory.Gem,
  'Support Skill Gem': ItemCategory.Gem,
  MetaSkillGem: ItemCategory.Gem
}
export function normalizeCategory (item: ParserState) {
  const mapped = item.category && CATEGORY_NAMES[item.category]
  if (mapped) item.category = mapped
}

// "Sockets: S S": rune and soul core sockets, no colours or links.
export const parseRuneSockets: ParserFn = (section, item) => {
  if (!section[0]?.startsWith(_$.SOCKETS)) return 'SECTION_SKIPPED'
  item.runeSockets = (section[0].slice(_$.SOCKETS.length).match(/S/g) ?? []).length
  return 'SECTION_PARSED'
}

// The section of what socketed runes and soul cores give: "... (rune)".
const RUNE_MARK = ' (rune)'
export const parseRuneMods: ParserFn = (section, item) => {
  if (!section.length || !section.every(line => line.endsWith(RUNE_MARK))) return 'SECTION_SKIPPED'
  item.runeMods = section.map(line => line.slice(0, -RUNE_MARK.length))
  return 'SECTION_PARSED'
}

// "Grants Skill: Level 17 Purity of Lightning" on sceptres, wands, staves.
export const parseGrantedSkill: ParserFn = (section, item) => {
  if (!_$.GRANTS_SKILL || !section[0]?.startsWith(_$.GRANTS_SKILL)) return 'SECTION_SKIPPED'
  item.grantedSkill = section[0].slice(_$.GRANTS_SKILL.length).trim()
  return 'SECTION_PARSED'
}

// Spirit sits with the base's other numbers, which the armour and weapon
// steps take as a whole section, so it's read from the copy.
const SPIRIT_LINE = /^Spirit: (\d+)/m
export function parseSpirit (item: ParserState) {
  const m = SPIRIT_LINE.exec(item.rawText)
  if (m) item.spirit = Number(m[1])
}

// A waystone's numbers: "Pack Size: +34% (augmented)".
const pct = (line: string, prefix: string | undefined) => parseInt(line.slice(prefix!.length).replace('+', ''), 10)
export const parseWaystone: ParserFn = (section, item) => {
  if (item.category !== ItemCategory.Map) return 'PARSER_SKIPPED'
  const ws: NonNullable<ParserState['waystone']> = {}
  let found = false
  const has = (line: string, prefix: string | undefined) => !!prefix && line.startsWith(prefix)
  for (const line of section) {
    if (has(line, _$.WAYSTONE_REVIVES)) { ws.revives = pct(line, _$.WAYSTONE_REVIVES); found = true }
    else if (has(line, _$.WAYSTONE_PACK_SIZE)) { ws.packSize = pct(line, _$.WAYSTONE_PACK_SIZE); found = true }
    else if (has(line, _$.WAYSTONE_MAGIC_MONSTERS)) { ws.magicMonsters = pct(line, _$.WAYSTONE_MAGIC_MONSTERS); found = true }
    else if (has(line, _$.WAYSTONE_RARE_MONSTERS)) { ws.rareMonsters = pct(line, _$.WAYSTONE_RARE_MONSTERS); found = true }
    else if (has(line, _$.WAYSTONE_DROP_CHANCE)) { ws.dropChance = pct(line, _$.WAYSTONE_DROP_CHANCE); found = true }
    else if (has(line, _$.WAYSTONE_RARITY)) { ws.itemRarity = pct(line, _$.WAYSTONE_RARITY); found = true }
    else if (has(line, _$.WAYSTONE_MONSTER_RARITY)) { ws.monsterRarity = pct(line, _$.WAYSTONE_MONSTER_RARITY); found = true }
    else if (has(line, _$.WAYSTONE_EFFECTIVENESS)) { ws.effectiveness = pct(line, _$.WAYSTONE_EFFECTIVENESS); found = true }
  }
  if (!found) return 'SECTION_SKIPPED'
  item.waystone = ws
  return 'SECTION_PARSED'
}

// ---------------------------------------------------------------- the list

// PoE 1 steps with no PoE 2 meaning.
const DROP = new Set<unknown>([STEP.parseFoulborn, STEP.parseFated, STEP.parseVestigial, STEP.parseHeistContract, STEP.parseHeistBlueprint])
// PoE 1 steps PoE 2 does its own way.
const SWAP = new Map<unknown, ParserStep[]>([
  [STEP.parseMapTier, [{ virtual: parseWaystoneTier }]],
  [STEP.findInDatabase, [{ virtual: STEP.findInDatabase }, { virtual: normalizeCategory }]],
  [STEP.parseMap, [parseWaystone]],
  [STEP.parseSockets, [parseRuneSockets, parseRuneMods, parseGrantedSkill]]
])

export function buildSteps (poe1: readonly ParserStep[] = POE1_STEPS): ParserStep[] {
  const out: ParserStep[] = []
  for (const step of poe1) {
    const fn = stepFn(step)
    if (DROP.has(fn)) continue
    const swap = SWAP.get(fn)
    out.push(...(swap ?? [step]))
  }
  out.push({ virtual: parseSpirit })
  return out
}

export const POE2_READER: GameReader = { steps: buildSteps(), prepare }
