// "unid" in PoE 2's Ctrl+Space: what the price check made of the last
// unidentified unique (from the art, or the only one that can drop), and for
// "unid <base>", every unique an unidentified one on that base can be, with
// prices, the ones that can't drop last. A provider of registry.ts.
import { shallowRef } from 'vue'
import { ITEMS_ITERATOR } from '@/assets/data'
import { unidLast, type UnidLast } from '@/web/woke/shared/unid-last'
import { matchRank } from '../search'
import type { Lookup, LookupCard, LookupContext, LookupRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'
import type { Poe2UnidRules } from '@/web/price-check/unidentified-resolver/poe2/rules'

export interface UnidBase { base: string, uniques: Array<{ name: string, icon: string }> }

const UNID = /^(unid(entified)?)\b\s*/i

const HOW: Record<UnidLast['how'], string> = {
  'art': 'Guessed from the art',
  'only-one': 'The only one on this base that can drop',
  'you': 'Your pick',
  'unsure': 'Not clear from the art',
  'list': 'Art not read: picked from the list'
}

function row (name: string, ctx: LookupContext, rules: Poe2UnidRules | null, note?: string): LookupRow {
  const out = rules?.ruledOut(name)
  return { label: name, chaos: ctx.price(name), item: { name }, dim: !!out, note: out ?? note }
}

/** Pure, for tests: the bases with more than one unique, the last guess, the rules. */
export function poe2UnidLookup (bases: readonly UnidBase[], last: UnidLast | null, rules: Poe2UnidRules | null): Lookup {
  return (query, ctx) => {
    const m = UNID.exec(query.trim())
    if (!m) return []
    const rest = query.trim().slice(m[0].length)
    const cards: LookupCard[] = []
    if (last && (!rest || matchRank(last.base, rest) >= 0)) {
      const picked = last.picked
      const rows = [...last.candidates, ...last.ruledOut].map(n => row(n, ctx, rules, n === picked ? 'picked' : undefined))
      cards.push({
        id: 'unid-last',
        group: 'Unidentified',
        name: picked ? `Last unid ${last.base}: ${picked}` : `Last unid ${last.base}`,
        sub: HOW[last.how],
        icon: 'fas fa-eye',
        tip: picked ? { name: picked } : undefined,
        sections: [
          { text: [last.how === 'art' || last.how === 'unsure' ? `${HOW[last.how]}: ${last.candidates.length} of ${last.candidates.length + last.ruledOut.length} uniques on the base compared.` : `${HOW[last.how]}.`] },
          { label: 'Could be', rows }
        ],
        actions: picked ? [{ label: 'Price check it', checkItem: { name: picked, namespace: 'UNIQUE' } }] : []
      })
    }
    if (rest.length >= 3) {
      const found = bases
        .map(b => ({ b, r: matchRank(b.base, rest) }))
        .filter(x => x.r >= 0)
        .sort((a, b) => a.r - b.r || a.b.base.length - b.b.base.length)
        .slice(0, 3)
      for (const { b } of found) {
        if (last && last.base === b.base && cards.length) continue
        const rows = b.uniques.map(u => row(u.name, ctx, rules))
          .sort((x, y) => Number(!!x.dim) - Number(!!y.dim) || (y.chaos ?? 0) - (x.chaos ?? 0))
        cards.push({
          id: `unid-base-${b.base}`,
          group: 'Unidentified',
          name: `Unidentified ${b.base}`,
          sub: `${b.uniques.length} uniques on this base`,
          icon: b.uniques[0]?.icon ?? 'fas fa-eye',
          tip: { name: b.base },
          sections: [
            { text: ['Price check an unidentified one and it tells them apart from the art.'] },
            { label: 'Can be', rows }
          ],
          actions: []
        })
      }
    }
    return cards
  }
}

let bases: UnidBase[] | null = null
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
  import('@/web/price-check/unidentified-resolver/poe2/rules')
    .then(m => m.loadPoe2UnidRules())
    .then(r => { rules.value = r }, e => { asked = false; console.warn('[search] PoE 2 unid rules', e) })
}

export const provider: Poe2SearchProvider = {
  id: 'unid',
  order: 60,
  lookup: () => {
    askForRules()
    return poe2UnidLookup(readBases(), unidLast.value, rules.value)
  }
}
