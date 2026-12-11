// PoE 2's item tooltip text, from the PoE 2 wiki pack (assets/data/poe2/wiki.ts):
// a unique's base, mods and flavour text, a gem's tags and description, a
// stackable's text and what it adds. public/data/tips is PoE 1's (a PoE 2
// Mageblood would show PoE 1's flask mods), so PoE 2 never reads it. An item
// the wiki pack doesn't have still gets a tooltip: its name and the price.
// Loaded only in PoE 2 (item-tip.ts imports it on the first hover there).
import { loadPoe2ItemText, loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2Gem, Poe2ItemText, Poe2Stackable, Poe2UniqueInfo, Poe2Uniques } from '@/assets/data/poe2/wiki'
import type { TipKind, TipLine, TipModel, TipTone, TipFrame } from '../tip-content'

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

export function poe2GemTip (name: string, g: Poe2Gem): TipModel {
  return {
    name,
    base: g.tags?.length ? g.tags.join(', ') : undefined,
    frame: g.attr ? GEM_FRAME[g.attr] : 'gem-w',
    sections: present([
      g.level && g.level > 1 ? [[{ text: 'Requires ', tone: 'label' }, { text: `Level ${g.level}`, tone: 'value' }]] : [],
      g.text ? [line(g.text, 'gem')] : []
    ])
  }
}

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
export function poe2Tip (name: string, kind: TipKind, uniques: Poe2Uniques | null, text: Poe2ItemText | null): TipModel | null {
  if (kind === 'unique') {
    const u = uniques?.get(name)
    if (u) return poe2UniqueTip(name, u)
  }
  const gem = text?.gem(name)
  if (gem) return poe2GemTip(name, gem)
  const stack = text?.stackable(name)
  if (stack) return poe2StackableTip(name, stack)
  return null
}

// Loads the pack (once) and builds the tooltip. A file that fails to load
// gives null, like a name the pack lacks.
export async function loadPoe2Tip (name: string, kind: TipKind): Promise<TipModel | null> {
  const [uniques, text] = await Promise.all([
    kind === 'unique' ? loadPoe2Uniques().catch(() => null) : Promise.resolve(null),
    kind === 'unique' ? Promise.resolve(null) : loadPoe2ItemText().catch(() => null)
  ])
  return poe2Tip(name, kind, uniques, text)
}
