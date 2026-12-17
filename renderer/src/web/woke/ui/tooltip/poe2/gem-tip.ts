// A PoE 2 gem's tooltip, as the game draws it: tags, level, cost or
// reservation, attack speed and damage, cast time, crit, cooldown,
// requirement, description, what it does at this level, what quality adds,
// and the uncut gem that makes it. Kept apart from tip.ts (which loads the
// wiki pack and the base data) so Ctrl+Space's gem cards draw it too.
import { parseGemVariant } from '../tip-content'
import type { TipLine, TipModel, TipTone, TipFrame, TipSource } from '../tip-content'
import type { Poe2Gem } from '@/assets/data/poe2/wiki'
import type { Poe2GemLevels } from '../../../search/poe2/cards'
import { UNCUT_NAME, uncutLine, uncutOf } from '../../../pob-builds/uncut'
import { gemAttributes } from './gem-attributes'
import { ITEM_BY_REF } from '@/assets/data'
import { POE2_GEM_ART, POE2_SKILL_ICON } from '@/assets/data/poe2/gem-art'

const line = (text: string, tone: TipTone): TipLine => [{ text, tone }]
const present = (sections: TipLine[][]) => sections.filter(s => s.length)

// The Gemling quality heading: short and dim, so it reads as extra and not
// as the game's own heading; its line keeps the game's mod blue (Guy, 13 Dec,
// pick B). Without a normal quality line it says it's quality.
export const GEMLING_LABEL = 'Gemling (Advanced Thaumaturgy):'
export const GEMLING_ONLY_LABEL = 'Gemling (Advanced Thaumaturgy), 20% Quality:'

const GEM_FRAME: Record<NonNullable<Poe2Gem['attr']>, TipFrame> = { strength: 'gem-r', dexterity: 'gem-g', intelligence: 'gem-b' }

// The in-game gem tooltip: tags, level, cost or reservation, cast time,
// crit, cooldown, requirement, description, then what it does at this level
// (the game files' numbers, data/poe2/gem-levels.json: every level 1 to 20;
// a corrupted 21 shows 20's, and says so) and what quality adds. GGG's
// recommended supports are left out (Guy: redundant).
export function poe2GemTip (name: string, g: Poe2Gem, more: { levels?: Poe2GemLevels, variant?: string } = {}): TipModel {
  const L = more.levels
  const { level: asked, quality } = parseGemVariant(more.variant)
  const have = Object.keys(L?.levels ?? {}).map(Number).sort((a, b) => a - b)
  const range = poe2GemRange(g, L)
  // No level asked (a sale, Ctrl+Space): the lowest it can be, its uncut tier.
  // A level under the gem's uncut tier can't be: the tier.
  const shownLevel = more.variant ? (range ? Math.max(range.min, asked) : asked) : range?.min ?? null
  const at = have.length ? (have.filter(l => l <= (shownLevel ?? 1)).pop() ?? have[0]) : null
  const row = at != null ? L?.levels?.[String(at)] : undefined
  // The game's level table for the level shown (a corrupted 21 needs what 20 does,
  // the table's last); with no level asked, the gem's
  // own (lowest) requirement.
  const req = shownLevel != null && g.class !== 'support' && L?.requires ? (L.requires[Math.min(shownLevel, L.requires.length - 1)] ?? 0) : g.level
  const figures: TipLine[] = []
  // The level bar shows the level; a support in 1.0 has none.
  // "Level: 7" first, as the game's skill tooltip has it (the wheel still moves it).
  if (shownLevel != null && g.class !== 'support') figures.push(pair('Level', String(shownLevel)))
  // Quality right under the level, its value augmented blue, as the game draws it.
  if (quality) figures.push(pair('Quality', `+${quality}%`, 'mod'))
  if (row?.reserve) figures.push(pair('Reservation', row.reserve))
  if (row?.cost) figures.push(pair('Cost', row.cost))
  // An attack's speed and damage as the game words them ("Attack Damage: 60%
  // of base"); a spell's damage is in its lines.
  const attack = !!g.tags?.includes('Attack')
  if (attack && row?.speed) figures.push(pair('Attack Speed', `${row.speed}% of base`))
  // 1.0 words it "Attack Damage: 127%".
  if (attack && row?.damage != null) figures.push(pair('Attack Damage', `${row.damage}%`))
  // A support's cast time is the skill it triggers (Overchannel's), not its own.
  // An attack shows no Cast Time in game (its "Added Attack Time" comes from
  // the skill's animation, which the data doesn't hold).
  if (L?.cast && g.class !== 'support' && !attack) figures.push(pair('Cast Time', `${L.cast} sec`))
  if (row?.cooldown) figures.push(pair('Cooldown Time', `${row.cooldown} sec`))
  if (L?.crit) figures.push(pair('Critical Hit Chance', `${L.crit}%`))
  const lines = [...(L?.static ?? []), ...(row?.lines ?? [])]
  // Past the game data's last level: the last level's numbers, and say so.
  const source = poe2GemSource(g)
  const between = at != null && shownLevel != null && (row?.lines?.length || row?.cost) && at !== shownLevel
  // Its stat sets as the game's tabs, each with its own lines at this level;
  // they take the place of the one list of lines.
  const tabList = L?.tabs && L.tabs.length > 1
    ? L.tabs.map(t => {
      // A tab's own Attack Damage and crit, as the game shows them on its tab.
        const dmg = attack && at != null ? t.damage?.[String(at)] : undefined
        const swap = [
          ...(dmg != null ? [pair('Attack Damage', `${dmg}%`)] : []),
          ...(t.crit != null ? [pair('Critical Hit Chance', `${t.crit}%`)] : [])
        ]
        return { name: t.name || name, lines: [...(t.static ?? []), ...(at != null ? t.levels?.[String(at)] ?? [] : [])].map(x => line(x, 'mod')), ...(swap.length ? { swap } : {}) }
      })
    : null
  // A view that draws no tabs (Ctrl+Space's card) shows the first tab's lines.
  const statLines = tabList ? tabList[0].lines : lines.map(t => line(t, 'mod'))
  // "Requires: One Hand Mace, Two Hand Mace", the game's second Requires line.
  const weapons: TipLine[] = L?.weapons?.length && g.class !== 'support' ? [[{ text: 'Requires: ', tone: 'faint' }, { text: L.weapons.join(', '), tone: 'text' }]] : []
  // The game's header says what kind of skill it is (its first tag: Attack,
  // Spell, Buff…); the rest are the tags line over its properties.
  const [kind, ...tags] = g.tags ?? []
  // "Requires: Level 31, 57 Int", as the game words it. A support needs no
  // attributes (a lineage support: "Requires: Level 65" only).
  const requires: TipLine[] = req && req > 1 ? [[{ text: 'Requires: ', tone: 'faint' }, { text: `Level ${req}`, tone: 'value' }, ...gemAttributes(req, g.class === 'support' ? undefined : L?.attributes).flatMap(a => [{ text: ', ', tone: 'faint' as const }, { text: String(a.value), tone: 'value' as const }, { text: ` ${a.name}`, tone: 'faint' as const }])]] : []
  // The tags, figures and requirements are one left-aligned block, as in game.
  const properties: TipLine[] = [...(tags.length ? [line(tags.join(', '), 'faint')] : []), ...figures, ...requires, ...weapons]
  const sections = present([
    properties,
    g.text ? [line(g.text, 'desc')] : [],
    statLines,
    between ? [line(`Numbers at level ${at}: the game data stops there`, 'dim')] : [],
    L?.quality ? [line('Additional Effects From 20% Quality:', 'label'), line(L.quality, 'mod')] : [],
    // What quality also adds for a Gemling Legionnaire with Advanced
    // Thaumaturgy (the game files' second quality stats).
    L?.altQuality ? [line(L.quality ? GEMLING_LABEL : GEMLING_ONLY_LABEL, 'dim'), line(L.altQuality, 'mod')] : [],
    // Where it comes from, in words: the hover tooltip ignores the mouse, so
    // the badge's own title can't be read there (Guy, 13 Dec, pick A). With
    // no uncut gem (lineage, granted), this line is all there is.
    [line(source.title, 'dim')]
  ])
  return {
    name,
    base: kind,
    // Its icon in the header's corner, as the game draws a gem.
    ...gemIcon(name),
    // Its picture, as the game's skill tooltip draws it (about 100 skills have one).
    ...(POE2_GEM_ART[name] ? { skillArt: `/images/poe2-gem-art/${POE2_GEM_ART[name]}` } : {}),
    frame: g.attr ? GEM_FRAME[g.attr] : 'gem-w',
    ...(range && shownLevel != null ? { level: { at: shownLevel, ...range } } : {}),
    // PoE 2 has no gem vendors: the uncut gem that makes it, as a badge in the header's corner.
    source,
    sections,
    ...(properties.length ? { left: [sections.indexOf(properties)] } : {}),
    ...(tabList ? { tabs: { at: sections.indexOf(statLines), list: tabList } } : {})
  }
}

// The levels a gem's numbers can be shown at: from its uncut tier (a gem
// cut from a level 13 uncut gem is never below 13) to the game data's last.
// None for a gem whose numbers don't change (most supports).
export function poe2GemRange (g: Poe2Gem, L: Poe2GemLevels | undefined): { min: number, max: number } | null {
  const have = Object.keys(L?.levels ?? {}).map(Number).sort((a, b) => a - b)
  if (have.length < 2) return null
  const max = have[have.length - 1]
  const min = Math.min(max, Math.max(have[0], g.tier ?? 1))
  return { min, max }
}

// The uncut gem badge: the uncut gem by name (its art and tooltip) and the
// lowest level that cuts it. A lineage support or granted skill has no
// badge: its title shows as a line instead.
export function poe2GemSource (g: Poe2Gem): TipSource {
  const u = uncutOf(g)
  const title = uncutLine(u)!
  if ('level' in u) return { text: UNCUT_NAME[u.kind], item: UNCUT_NAME[u.kind], level: u.level, title }
  return { text: u.kind === 'lineage' ? 'Lineage support' : 'Granted', title }
}

const pair = (label: string, value: string, tone: TipTone = 'value'): TipLine => [{ text: `${label}: `, tone: 'label' }, { text: value, tone }]

// The skill's own icon, as the game's skill tooltip draws it; else the gem's.
function gemIcon (name: string): { icon?: string } {
  if (POE2_SKILL_ICON[name]) return { icon: `/images/poe2-skill-icons/${POE2_SKILL_ICON[name]}` }
  const icon = ITEM_BY_REF('GEM', name)?.find(r => r.icon && r.icon !== '%NOT_FOUND%')?.icon
  return icon ? { icon } : {}
}
