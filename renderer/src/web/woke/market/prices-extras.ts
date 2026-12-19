// The Prices tab's extras (round-2 polish, Guy's picks A, 2026-12-20):
// - "Also in": how many hits a typed word has in each other category, read
//   from the dense chunks APT keeps (names only, once per category per load).
// - The row's poe.ninja numbers (1 day, 7 days, the picked range, the days it
//   was priced), shown in the row's item tip instead of greyed menu rows.
import { weekChange } from './browser'
import type { Category, CategoryGroup, MarketRow } from './browser'

const ENTRY_START = '{"name":'

// Each category's "name variant" texts, lowercased, as filterRows matches them.
// Categories are cached per price load (browser.ts categoryGroups), so this is too.
const nameCache = new WeakMap<Category, string[]>()

export function categoryNames (c: Category): string[] {
  const hit = nameCache.get(c)
  if (hit) return hit
  const out: string[] = []
  const lines = c.chunk.lines
  let pos = lines.indexOf(ENTRY_START)
  while (pos !== -1) {
    // Entries hold no nested objects: the first closing brace ends one (parse.ts).
    const end = lines.indexOf('}', pos)
    if (end === -1) break
    try {
      const info = JSON.parse(lines.slice(pos, end + 1)) as { name?: unknown, variant?: unknown, chaos?: unknown }
      if (typeof info.name === 'string' && typeof info.chaos === 'number') {
        out.push(`${info.name} ${typeof info.variant === 'string' ? info.variant : ''}`.toLowerCase())
      }
    } catch {}
    pos = lines.indexOf(ENTRY_START, end)
  }
  for (const r of c.extra ?? []) out.push(`${r.name} ${r.variant}`.toLowerCase())
  nameCache.set(c, out)
  return out
}

export interface AlsoIn { category: Category, count: number }

// Other categories with hits for `query` (two letters or more), most hits first.
export function alsoIn (groups: CategoryGroup[], query: string, current: string | undefined): AlsoIn[] {
  const q = query.trim().toLowerCase()
  if (q.length < 2) return []
  const words = q.split(/\s+/).filter(Boolean)
  const out: AlsoIn[] = []
  for (const g of groups) {
    for (const c of g.categories) {
      if (c.type === current) continue
      let count = 0
      for (const text of categoryNames(c)) if (words.every(w => text.includes(w))) count++
      if (count) out.push({ category: c, count })
    }
  }
  return out.sort((a, b) => b.count - a.count)
}

// Seven days, filled for each day poe.ninja priced it, hollow for a day without.
export function pricedDots (gaps: number, days = 7): string {
  const off = Math.max(0, Math.min(days, Math.round(gaps)))
  return '●'.repeat(days - off) + '○'.repeat(off)
}

// The row's item tip lines: what the right-click menu used to list, greyed.
// `range`: the picked time range, added when it isn't poe.ninja's own 7 days.
export function rowTipNote (r: MarketRow, range: { id: string, long: string }, pct: (v: number) => string, noPrice: string): string {
  if (r.est || r.noPrice) return noPrice
  const week = weekChange(r.graph)
  const nums = [
    `1 day: ${r.dayChange == null ? 'not enough data' : pct(r.dayChange)}`,
    `7 days: ${week == null ? 'not enough data' : pct(week)}`
  ]
  if (range.id !== '7d') nums.push(`${range.long}: ${r.change == null ? 'not enough data' : pct(r.change)}`)
  const days = `${pricedDots(r.gaps)}  ${r.gaps ? `No price on about ${r.gaps} of every 7 days` : 'Priced every day'}`
  return `${nums.join(' · ')}\n${days}`
}
