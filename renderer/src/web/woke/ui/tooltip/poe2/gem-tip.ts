// A PoE 2 gem's tooltip, as the game draws it: tags, level, cost or
// reservation, attack speed and damage, cast time, crit, cooldown,
// requirement, description, what it does at this level, what quality adds,
// and the uncut gem that makes it. Kept apart from tip.ts (which loads the
// wiki pack and the base data) so Ctrl+Space's gem cards draw it too.
import { parseGemVariant } from '../tip-content'
import type { TipLine, TipModel, TipTone, TipFrame } from '../tip-content'
import type { Poe2Gem } from '@/assets/data/poe2/wiki'
import type { Poe2GemLevels } from '../../../search/poe2/cards'
import { uncutLine, uncutOf } from '../../../pob-builds/uncut'

const line = (text: string, tone: TipTone): TipLine => [{ text, tone }]
const present = (sections: TipLine[][]) => sections.filter(s => s.length)

const GEM_FRAME: Record<NonNullable<Poe2Gem['attr']>, TipFrame> = { strength: 'gem-r', dexterity: 'gem-g', intelligence: 'gem-b' }

// The in-game gem tooltip: tags, level, cost or reservation, cast time,
// crit, cooldown, requirement, description, then what it does at this level
// (the game files' numbers, data/poe2/gem-levels.json: every level 1 to 20;
// a corrupted 21 shows 20's, and says so) and what quality adds. GGG's
// recommended supports are left out (Guy: redundant).
export function poe2GemTip (name: string, g: Poe2Gem, more: { levels?: Poe2GemLevels, variant?: string } = {}): TipModel {
  const L = more.levels
  const { level: asked, quality } = parseGemVariant(more.variant)
  const shownLevel = more.variant ? asked : null
  const have = Object.keys(L?.levels ?? {}).map(Number).sort((a, b) => a - b)
  const at = have.length ? (have.filter(l => l <= (shownLevel ?? 1)).pop() ?? have[0]) : null
  const row = at != null ? L?.levels?.[String(at)] : undefined
  // The game's level table for the level shown (a corrupted 21 needs what 20 does,
  // the table's last); with no level asked, the gem's
  // own (lowest) requirement.
  const req = shownLevel != null && g.class !== 'support' && L?.requires ? (L.requires[Math.min(shownLevel, L.requires.length - 1)] ?? 0) : g.level
  const figures: TipLine[] = []
  if (shownLevel != null) figures.push(pair('Level', String(shownLevel)))
  if (row?.reserve) figures.push(pair('Reservation', row.reserve))
  if (row?.cost) figures.push(pair('Cost', row.cost))
  // An attack's speed and damage as the game words them ("Attack Damage: 60%
  // of base"); a spell's damage is in its lines.
  const attack = !!g.tags?.includes('Attack')
  if (attack && row?.speed) figures.push(pair('Attack Speed', `${row.speed}% of base`))
  if (attack && row?.damage != null) figures.push(pair('Attack Damage', `${row.damage}% of base`))
  // A support's cast time is the skill it triggers (Overchannel's), not its own.
  if (L?.cast && g.class !== 'support') figures.push(pair('Cast Time', `${L.cast} sec`))
  if (row?.cooldown) figures.push(pair('Cooldown Time', `${row.cooldown} sec`))
  if (L?.crit) figures.push(pair('Critical Hit Chance', `${L.crit}%`))
  if (quality) figures.push(pair('Quality', `+${quality}%`))
  const lines = [...(L?.static ?? []), ...(row?.lines ?? [])]
  // No level asked (a sale, Ctrl+Space): the numbers are level 1's, and say so.
  const between = at != null && (row?.lines?.length || row?.cost) && at !== shownLevel
  return {
    name,
    base: g.tags?.length ? g.tags.join(', ') : undefined,
    frame: g.attr ? GEM_FRAME[g.attr] : 'gem-w',
    sections: present([
      figures,
      req && req > 1 ? [[{ text: 'Requires ', tone: 'label' }, { text: `Level ${req}`, tone: 'value' }]] : [],
      g.text ? [line(g.text, 'gem')] : [],
      lines.map(t => line(t, 'mod')),
      between ? [line(shownLevel == null ? `Numbers at level ${at}` : `Numbers at level ${at}: the game data stops there`, 'dim')] : [],
      L?.quality ? [line('Additional Effects From 20% Quality:', 'label'), line(L.quality, 'mod')] : [],
      // PoE 2 has no gem vendors: the uncut gem that makes it.
      [line(uncutLine(uncutOf(g))!, 'dim')]
    ])
  }
}

const pair = (label: string, value: string): TipLine => [{ text: `${label}: `, tone: 'label' }, { text: value, tone: 'value' }]

