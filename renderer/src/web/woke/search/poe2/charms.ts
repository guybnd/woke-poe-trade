// "charms" (and "flasks") in PoE 2's Ctrl+Space (Guy's picks, 17 Dec): every
// charm with what sets it off, what it does and its level, then the unique
// charms, priced. From the wiki pack's item text (data/poe2/item-text.json).
// PoE 1 has no charms; its flasks are the unique list's ("unique flasks").
// A provider of registry.ts.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { loadPoe2ItemText } from '@/assets/data/poe2/wiki'
import type { Poe2Flask } from '@/assets/data/poe2/wiki'
import { loadUniques } from '../lookups/unique-lists'
import type { UniqueEntry } from '../lookups/unique-lists'
import type { Lookup, LookupCard } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const WORDS: Record<string, 'charm' | 'flask'> = { 'charm': 'charm', 'charms': 'charm', 'flask': 'flask', 'flasks': 'flask', 'all charms': 'charm', 'all flasks': 'flask' }

/** Pure, for tests. */
export function charmLookup (flasks: Record<string, Pick<Poe2Flask, 'kind' | 'level' | 'lines' | 'buff' | 'recovers' | 'seconds'>>, uniques: readonly UniqueEntry[]): Lookup {
  return (query, ctx) => {
    const kind = WORDS[query.trim().toLowerCase().replace(/\s+/g, ' ')]
    if (!kind) return []
    const mine = Object.entries(flasks).filter(([, f]) => (f.kind === 'charm') === (kind === 'charm')).sort((a, b) => (a[1].level ?? 0) - (b[1].level ?? 0) || a[0].localeCompare(b[0]))
    if (!mine.length) return []
    const named = uniques.filter(u => u.category === (kind === 'charm' ? 'Charm' : 'Flask'))
      .sort((a, b) => (ctx.price(b.name) ?? -1) - (ctx.price(a.name) ?? -1) || a.name.localeCompare(b.name))
    const label = kind === 'charm' ? 'Charms' : 'Flasks'
    const card: LookupCard = {
      id: `poe2:${kind}s`,
      group: 'Items',
      name: label,
      sub: `${mine.length}${kind === 'charm' ? ' · what sets each off' : ''}`,
      icon: 'fas fa-flask',
      sections: [
        {
          table: {
            head: kind === 'charm' ? ['Charm', 'Used when', 'Does', 'Level'] : ['Flask', 'Does', 'Level'],
            rows: mine.map(([name, f]) => ({
              cells: kind === 'charm'
                ? [{ text: '', items: [{ name, label: name }] }, (f.lines ?? []).join('; ').replace(/^Used when /, ''), (f.buff ?? []).join('; '), String(f.level ?? '')]
                : [{ text: '', items: [{ name, label: name }] }, [f.recovers ? `Recovers ${f.recovers} ${f.kind === 'mana' ? 'Mana' : 'Life'} over ${f.seconds ?? '?'}s` : '', ...f.lines ?? []].filter(Boolean).join('; '), String(f.level ?? '')]
            }))
          }
        },
        ...named.length ? [{ label: `Unique ${label.toLowerCase()}`, rows: named.map(u => ({ label: u.name, item: { name: u.name }, chaos: ctx.price(u.name), note: u.base })) }] : []
      ],
      actions: []
    }
    return [card]
  }
}

const flasks = shallowRef<Record<string, Poe2Flask> | null>(null)
let asked = false
let generation = 0
onSharedDataChange(() => { generation++; flasks.value = null; asked = false })

export const provider: Poe2SearchProvider = {
  id: 'charms',
  order: 59,
  lookup: () => {
    if (!asked) {
      asked = true
      const mine = generation
      loadPoe2ItemText().then(t => { if (mine === generation) flasks.value = t.file.flasks ?? {} }, e => { if (mine === generation) asked = false; console.warn('[search] PoE 2 charms', e) })
    }
    return flasks.value ? charmLookup(flasks.value, loadUniques()) : () => []
  }
}
