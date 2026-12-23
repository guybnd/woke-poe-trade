// What Ctrl+Space finds: every provider's rows and cards for a query, in the
// palette's order.
import type { WidgetManager } from '@/web/overlay/interfaces'
import { computed } from 'vue'
import { AppConfig } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { isPoe2Data } from '@/assets/data'
import { isWidgetTypeOn } from '../modules'
import { useTradePrices } from '../shared/unid-prices'
import { nowMinute } from '../ui/format'
import { cardSections } from './entries'
import type { Entry, Found } from './entries'
import { snapshotPrice } from './game-snapshot'
import type { LookupCard, LookupContext } from './lookups/types'
import type { SearchPrices } from './prices'
import { lookupsOf } from './provider'
import type { ProviderRows, SearchProvider } from './provider'
import { arrangeSections } from './search'

/** The game's cards. `typed`: what's in the box now. */
export function useSearchCards (wm: WidgetManager, prices: SearchPrices, providers: () => readonly SearchProvider[], typed: () => string) {
  const leagues = useLeagues()
  const ninja = usePoeninja()
  const tradePrices = useTradePrices()
  const base = computed(() => {
    const league = leagues.selectedId.value
    // woke: PoE 2's day-one stand-ins (poe2/ninja.ts) aren't in the snapshot:
    // a name it lacks is read from the loaded prices directly.
    const loose = isPoe2Data()
      ? (name: string) => ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
      : () => null
    return {
      price: snapshotPrice(prices.items.value, loose),
      items: prices.items.value,
      divine: prices.divine.value,
      league: league ? { name: league, startedAt: leagues.startedAt.value } : null,
      unid: (name: string) => league ? tradePrices.get(league, name)?.chaos ?? null : null
    }
  })
  // Kept apart from the prices, so switching a tool doesn't rebuild them.
  const tools = computed(() => new Set(wm.widgets.value.filter(w => isWidgetTypeOn(AppConfig(), w.wmType)).map(w => w.wmType)))
  // Re-read every 30 s, so countdowns tick while the palette is open.
  const context = (): LookupContext => ({ ...base.value, tools: tools.value, now: nowMinute.value })
  const lookups = computed(() => lookupsOf(providers(), typed))

  return {
    tools,
    price: (name: string) => base.value.price(name),
    cards (q: string): LookupCard[] {
      const ctx = context()
      return lookups.value.flatMap(l => l(q, ctx))
    },
    // An example's real answer: "1 mirror in div" shows today's divines.
    // The first answer in lookup order, as `cards` would list it: stops at
    // the lookup that answers (the calculator, first), so the empty box doesn't
    // run every lookup for each example (Ctrl+Space's first open: 180 ms in
    // PoE 1, 430 ms in PoE 2).
    answer (q: string): string | null {
      const ctx = context()
      for (const l of lookups.value) {
        const card = l(q, ctx).find(c => c.group === 'Answer')
        if (card) return card.name
      }
      return null
    }
  }
}

/** Every group of a search, in order. `rows`: the providers with rows of their own. */
export function searchSections (q: string, rows: readonly SearchProvider[], cards: readonly LookupCard[]): Found[] {
  const found: ProviderRows[] = rows.map(p => p.rows!(q))
  const sections = arrangeSections<Entry>(q, {
    answer: cardSections(cards, ['Answer']),
    items: found.flatMap(r => r.items ?? []),
    cards: cardSections(cards, null, ['Answer', 'Search the web']),
    tools: found.flatMap(r => r.tools ?? []),
    rest: withoutRepeats(found.flatMap(r => r.rest ?? [])),
    web: cardSections(cards, ['Search the web'])
  })
  return found.reduce((s, r) => r.place ? r.place(s) : s, sections)
}

// A command and a setting row of the same name ("Check for updates"): the
// command, first, does more.
function withoutRepeats (groups: Found[]): Found[] {
  const named = new Set<string>()
  return groups.map(g => {
    const entries = g.entries.filter(e => !named.has(e.name.toLowerCase()))
    for (const e of g.entries) named.add(e.name.toLowerCase())
    return { ...g, entries }
  })
}
