// PoE 2's item tooltip text, from the PoE 2 wiki pack (assets/data/poe2/wiki.ts):
// a unique's base, mods and flavour text, a gem's tags and description, a
// stackable's text and what it adds. public/data/tips is PoE 1's (a PoE 2
// Mageblood would show PoE 1's flask mods), so PoE 2 never reads it. An item
// the wiki pack doesn't have still gets a tooltip: its name and the price.
// Loaded only in PoE 2 (item-tip.ts imports it on the first hover there).
import { loadPoe2ItemText, loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2Gem, Poe2ItemText, Poe2Stackable, Poe2UniqueInfo, Poe2Uniques } from '@/assets/data/poe2/wiki'
import type { TipKind, TipLine, TipModel, TipTone, TipFrame } from '../tip-content'
import { parseGemVariant } from '../tip-content'
import type { Poe2GemLevels } from '../../../search/poe2/cards'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { uncutLine, uncutOf } from '../../../pob-builds/uncut'

const line = (text: string, tone: TipTone): TipLine => [{ text, tone }]
const present = (sections: TipLine[][]) => sections.filter(s => s.length)
// The wiki keeps a random mod's placeholder in angle brackets: "<Random ... modifier>".
const modText = (m: string) => m.replace(/^<(.+)>$/, '$1')

// Where it comes from when that isn't a random drop, as Ctrl+Space's card says
// (search/poe2/cards.ts): gone from the game, never dropped (a vendor or quest
// item), or only from somewhere.
function dropLines (u: Poe2UniqueInfo): TipLine[] {
  if (u.removed) return [line('Not in the game now', 'corrupted')]
  if (u.noDrop) return [line("Doesn't drop", 'corrupted'), ...(u.drop ? [line(u.drop, 'dim')] : [])]
  if (u.restricted && u.drop) return [line('Not a random drop', 'corrupted'), line(u.drop, 'dim')]
  return []
}

export function poe2UniqueTip (name: string, u: Poe2UniqueInfo): TipModel {
  return {
    name,
    base: u.base || undefined,
    frame: 'unique',
    sections: present([
      u.level && u.level > 1 ? [[{ text: 'Requires ', tone: 'label' }, { text: `Level ${u.level}`, tone: 'value' }]] : [],
      (u.implicit ?? []).map(m => line(modText(m), 'mod')),
      (u.explicit ?? []).map(m => line(modText(m), 'mod')),
      (u.flavour ?? []).map(f => line(f, 'flavour')),
      dropLines(u)
    ])
  }
}

const GEM_FRAME: Record<NonNullable<Poe2Gem['attr']>, TipFrame> = { strength: 'gem-r', dexterity: 'gem-g', intelligence: 'gem-b' }

// The in-game gem tooltip: tags, level, cost or reservation, cast time,
// crit, cooldown, requirement, description, then what it does at this level
// (the game files' numbers, data/poe2/gem-levels.json: levels 1, 5, 10, 15
// and 20, so a level between shows the one below it, and says so), what
// quality adds, and GGG's recommended supports.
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
  if (L?.cast) figures.push(pair('Cast Time', `${L.cast} sec`))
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
      between ? [line(shownLevel == null ? `Numbers at level ${at}` : `Numbers at level ${at}: the game data has levels ${have.join(', ')}`, 'dim')] : [],
      L?.quality ? [line('Additional Effects From 20% Quality:', 'label'), line(L.quality, 'mod')] : [],
      L?.supports?.length ? [line('Recommended supports:', 'label'), line(L.supports.join(', '), 'dim')] : [],
      // PoE 2 has no gem vendors: the uncut gem that makes it.
      [line(uncutLine(uncutOf(g))!, 'dim')]
    ])
  }
}

const pair = (label: string, value: string): TipLine => [{ text: `${label}: `, tone: 'label' }, { text: value, tone: 'value' }]

export function poe2StackableTip (name: string, s: Poe2Stackable): TipModel {
  const augment = s.augment
  return {
    name,
    frame: 'currency',
    sections: present([
      (s.stats ?? []).map(t => line(t, 'mod')),
      augment ? augment.stats.map(t => line(t, 'mod')) : [],
      augment?.bonded?.length ? [line('Bonded:', 'label'), ...augment.bonded.map(t => line(t, 'mod'))] : [],
      s.text ? [line(s.text, 'text')] : [],
      s.help ? [line(s.help, 'dim')] : []
    ])
  }
}

// The tooltip for a name: the wiki's text when it has the item, else null so
// the caller's own fallback (a sale's gem with level and quality) or the name
// with its price shows instead.
export function poe2Tip (name: string, kind: TipKind, uniques: Poe2Uniques | null, text: Poe2ItemText | null, gem?: { levels?: (name: string) => Poe2GemLevels | undefined, variant?: string }): TipModel | null {
  if (kind === 'unique') {
    const u = uniques?.get(name)
    if (u) return poe2UniqueTip(name, u)
  }
  const gemText = text?.gem(name)
  if (gemText) return poe2GemTip(name, gemText, { levels: gem?.levels?.(name), variant: gem?.variant })
  const stack = text?.stackable(name)
  if (stack) return poe2StackableTip(name, stack)
  return null
}

// PoE 2 gems' numbers by level (scripts/game-data/poe2-gems.mjs), loaded on
// the first gem tooltip; tried again a minute after a failed load.
type GemLevelsFile = { gems: Record<string, Poe2GemLevels>, requires?: number[] }
let gemFile: Promise<GemLevelsFile | null> | null = null
let gemAskedAt = 0
onSharedDataChange(() => { gemFile = null; gemAskedAt = 0 })
function loadGemLevels (): Promise<GemLevelsFile | null> {
  if (gemFile) return gemFile
  if (Date.now() - gemAskedAt < 60_000) return Promise.resolve(null)
  gemAskedAt = Date.now()
  const asked = fetch(dataFileUrl('poe2/gem-levels.json'))
    .then(r => { if (!r.ok) throw new Error(`gem-levels.json: HTTP ${r.status}`); return r.json() as Promise<GemLevelsFile> })
    .catch((e) => { console.warn('[tip] PoE 2 gem levels', e); if (gemFile === asked) gemFile = null; return null })
  gemFile = asked
  return asked
}

// Loads the pack (once) and builds the tooltip. A file that fails to load
// gives null, like a name the pack lacks. `held`: adds "You have N" (stash
// sync's public tabs, pick "youhave") to an item or card.
export async function loadPoe2Tip<M> (name: string, kind: TipKind, variant?: string, held?: (m: TipModel, name: string, market: M) => Promise<TipModel>, market?: M): Promise<TipModel | null> {
  const [uniques, text] = await Promise.all([
    kind === 'unique' ? loadPoe2Uniques().catch(() => null) : Promise.resolve(null),
    kind === 'unique' ? Promise.resolve(null) : loadPoe2ItemText().catch(() => null)
  ])
  // Only a gem needs its levels.
  const levels = text?.gem(name) ? await loadGemLevels() : null
  const gems = levels?.gems
  const own = (n: string) => gems && Object.prototype.hasOwnProperty.call(gems, n) ? gems[n] : undefined
  // A gem the file lists without its own level requirements uses the shared table.
  const withRequires = (n: string) => { const g = own(n); return g && levels?.requires && !g.requires ? { ...g, requires: levels.requires } : g }
  const model = poe2Tip(name, kind, uniques, text, { levels: withRequires, variant })
  return model && held && (kind === 'item' || kind === 'card') ? await held(model, name, market!) : model
}
