// PoE 2's profit from sales (poe2/sales-income.ts), for Session story's night
// card, nights list and Map history. null in PoE 1 (stash reads), and until
// the chunk is in: PoE 1 never loads it.
import { shallowRef } from 'vue'
import { gameProfile } from '../game'
import type { SalesIncome } from './poe2/sales-income'

const income = shallowRef<SalesIncome | null>(null)
let asked = false

// Call from a component's setup (or a lookup): the first call loads the chunk.
export function salesIncome () {
  if (!asked && gameProfile().income === 'sales') {
    asked = true
    import('./poe2/sales-income')
      .then(m => { income.value = m.useSalesIncome() })
      .catch(e => { console.warn('[analytics] could not load PoE 2 sales income', e) })
  }
  return income
}
