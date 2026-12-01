// PoE 2's Flasks and charms page (PoE 1's Flasks page): per base, NeverSink
// decides, or you always show or hide it; and any flask or charm from a
// quality up. Written as rules under your own rules and over NeverSink's,
// so they win over NeverSink's flask and charm steps. Flasks and charms drop
// Normal or Magic in PoE 2, and uniques are never touched.
import type { FilterAction, FilterBlock } from '../parse'
import { addedBlock } from '../rules'

export const CHARMS_TYPE = 'woke->charms'
export const CHARM_CLASSES = ['Charms', 'Life Flasks', 'Mana Flasks'] as const

export type CharmPick = 'Show' | 'Hide'

export interface Charms2 {
  // Base → your choice; a base left out is NeverSink's.
  bases: Record<string, CharmPick>
  // Show any flask or charm with at least this quality (null: off).
  quality: number | null
}

export const QUALITY_STEPS = [10, 15, 18, 20] as const

export function defaultCharms2 (): Charms2 {
  return { bases: {}, quality: null }
}

const NAME = /^[A-Za-z' -]{2,60}$/

export function normalizeCharms2 (raw: unknown): Charms2 {
  const d = defaultCharms2()
  if (!raw || typeof raw !== 'object') return d
  const r = raw as Partial<Charms2>
  const bases: Record<string, CharmPick> = {}
  if (r.bases && typeof r.bases === 'object') {
    for (const [k, v] of Object.entries(r.bases)) if (NAME.test(k) && (v === 'Show' || v === 'Hide')) bases[k] = v
  }
  const q = Number(r.quality)
  return { bases, quality: r.quality != null && Number.isInteger(q) && q >= 1 && q <= 20 ? q : null }
}

export const charmsCount = (c: Charms2 | undefined) => c ? Object.keys(c.bases).length + (c.quality != null ? 1 : 0) : 0

// The look a shown flask or charm gets: NeverSink's own best flask or charm
// step's (passed in), else a plain bright one.
const PLAIN: FilterAction[] = [
  { key: 'SetFontSize', args: ['40'] },
  { key: 'SetTextColor', args: ['255', '255', '255', '255'] },
  { key: 'SetBorderColor', args: ['50', '200', '125', '255'] },
  { key: 'SetBackgroundColor', args: ['20', '60', '40', '240'] }
]

const normalOrMagic = { key: 'Rarity', op: '<=', count: null, values: ['Magic'] }
const ofClasses = { key: 'Class', op: '==', count: null, values: [...CHARM_CLASSES] }

// `known`: base names the game knows (one it doesn't fails the whole file).
export function charmBlocks (c: Charms2 | undefined, look: FilterAction[] | null, known: (name: string) => boolean = () => true): FilterBlock[] {
  if (!c) return []
  const out: FilterBlock[] = []
  const actions = (look?.length ? look : PLAIN).map(a => ({ key: a.key, args: [...a.args] }))
  const pick = (v: CharmPick) => Object.entries(c.bases).filter(([b, x]) => x === v && known(b)).map(([b]) => b).sort()
  const hide = pick('Hide')
  if (hide.length) {
    out.push(addedBlock(CHARMS_TYPE, 'hide', 'flasks and charms you hide', [ofClasses, normalOrMagic, { key: 'BaseType', op: '==', count: null, values: hide }], 'Hide', 'Flasks and charms'))
  }
  const show = pick('Show')
  if (show.length) {
    const b = addedBlock(CHARMS_TYPE, 'show', 'flasks and charms you always show', [ofClasses, normalOrMagic, { key: 'BaseType', op: '==', count: null, values: show }], 'Show', 'Flasks and charms')
    b.actions = actions.map(a => ({ ...a, args: [...a.args] }))
    out.push(b)
  }
  if (c.quality != null) {
    const b = addedBlock(CHARMS_TYPE, 'quality', `flasks and charms of ${c.quality}% quality or more`, [ofClasses, normalOrMagic, { key: 'Quality', op: '>=', count: null, values: [String(c.quality)] }], 'Show', 'Flasks and charms')
    b.actions = actions.map(a => ({ ...a, args: [...a.args] }))
    out.push(b)
  }
  return out
}
