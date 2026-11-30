// Ctrl+Space in PoE 2: search poe2wiki or poe2db for what you typed, last in
// the list like PoE 1's "Search the web" (search/lookups/answers.ts).
import type { Lookup } from '@/web/woke/search/lookups/types'
import type { Poe2SearchProvider } from '@/web/woke/search/poe2/registry'

export const poe2WebLookup: Lookup = (query) => {
  const q = query.trim()
  if (q.length < 2) return []
  const enc = encodeURIComponent(q)
  return [
    { site: 'poe2wiki', url: `https://www.poe2wiki.net/index.php?search=${enc}`, icon: 'fas fa-book' },
    { site: 'poe2db', url: `https://poe2db.tw/us/search?q=${enc}`, icon: 'fas fa-database' }
  ].map(s => ({
    id: `web:${s.site}`,
    group: 'Search the web',
    name: `Search ${s.site} for "${q}"`,
    sub: 'Opens in your browser',
    icon: s.icon,
    sections: [{ text: [`Opens ${s.site}'s search with what you typed.`] }],
    actions: [{ label: `Open ${s.site}`, url: s.url }]
  }))
}

export const provider: Poe2SearchProvider = { id: 'web', lookup: () => poe2WebLookup }
