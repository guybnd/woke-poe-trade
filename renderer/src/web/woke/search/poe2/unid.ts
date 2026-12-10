// "unid <base>" in PoE 2's Ctrl+Space: every unique an unidentified one on
// that base can be, with prices, the ones that can't drop last and dim (Guy's
// pick B: the base list only). A provider of registry.ts.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { ITEMS_ITERATOR } from '@/assets/data'
import { matchRank } from '../search'
import type { Lookup, LookupCard, LookupContext, LookupRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'
import type { Poe2UnidRules } from '@/web/price-check/unidentified-resolver/poe2/rules'

export interface UnidBase { base: string, uniques: Array<{ name: string, icon: string }> }

const UNID = /^(unid(entified)?)\b\s*/i

function row (name: string, ctx: LookupContext, rules: Poe2UnidRules | null): LookupRow {
  const out = rules?.ruledOut(name)
  return { label: name, chaos: ctx.price(name), item: { name }, dim: !!out, note: out ?? undefined }
}

/** Pure, for tests: the bases with more than one unique, and the rules. */
export function poe2UnidLookup (bases: readonly UnidBase[], rules: Poe2UnidRules | null): Lookup {
  return (query, ctx) => {
    const m = UNID.exec(query.trim())
    if (!m) return []
    const rest = query.trim().slice(m[0].length)
    if (rest.length < 3) return []
    return bases
      .map(b => ({ b, r: matchRank(b.base, rest) }))
      .filter(x => x.r >= 0)
      .sort((a, b) => a.r - b.r || a.b.base.length - b.b.base.length)
      .slice(0, 3)
      .map(({ b }): LookupCard => ({
        id: `unid-base-${b.base}`,
        group: 'Unidentified',
        name: `Unidentified ${b.base}`,
        sub: `${b.uniques.length} uniques on this base`,
        icon: b.uniques[0]?.icon ?? 'fas fa-eye',
        tip: { name: b.base },
        sections: [
          { text: ['Price check an unidentified one and it tells them apart from the art.'] },
          {
            label: 'Can be',
            rows: b.uniques.map(u => row(u.name, ctx, rules))
              .sort((x, y) => Number(!!x.dim) - Number(!!y.dim) || (y.chaos ?? 0) - (x.chaos ?? 0))
          }
        ],
        actions: []
      }))
  }
}

let bases: UnidBase[] | null = null
let generation = 0
onSharedDataChange(() => { generation++; bases = null; asked = false; rules.value = null })
function readBases (): UnidBase[] {
  if (bases) return bases
  const by = new Map<string, Map<string, string>>()
  for (const it of ITEMS_ITERATOR('"namespace":"UNIQUE"')) {
    if (!it.unique || /^INCOMPLETE$/i.test(it.refName)) continue
    let m = by.get(it.unique.base)
    if (!m) by.set(it.unique.base, m = new Map())
    if (!m.has(it.refName)) m.set(it.refName, it.icon)
  }
  const out = [...by].filter(([, m]) => m.size > 1)
    .map(([base, m]) => ({ base, uniques: [...m].map(([name, icon]) => ({ name, icon })) }))
  // The data isn't loaded yet: try again on the next search.
  if (out.length) bases = out
  return out
}

const rules = shallowRef<Poe2UnidRules | null>(null)
let asked = false
function askForRules () {
  if (asked) return
  asked = true
  const mine = generation
  import('@/web/price-check/unidentified-resolver/poe2/rules')
    .then(m => m.loadPoe2UnidRules())
    .then(r => { if (mine === generation) rules.value = r }, e => { if (mine === generation) asked = false; console.warn('[search] PoE 2 unid rules', e) })
}

export const provider: Poe2SearchProvider = {
  id: 'unid',
  order: 60,
  lookup: () => {
    askForRules()
    return poe2UnidLookup(readBases(), rules.value)
  }
}
