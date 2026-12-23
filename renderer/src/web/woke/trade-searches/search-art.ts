// ts-art: the art of the item a saved search asks for. Read from the link's
// `?q=` query (name: a unique, type: a base or gem), else from the search's
// name ("Two-Toned Boots: Fire Resistance…", "Mageblood live snipe",
// "Spark 21/20"). Either game: gameIcon reads the loaded game's item data.
import { gameIcon } from '../ui/game-icons'

const NS = ['UNIQUE', 'ITEM', 'GEM'] as const

function fromQuery (url: string): string | null {
  try {
    const q = new URL(url).searchParams.get('q')
    if (!q) return null
    const query = (JSON.parse(q) as { query?: { name?: unknown, type?: unknown } }).query
    const pick = (v: unknown) => typeof v === 'string' ? v : (v && typeof (v as { option?: unknown }).option === 'string') ? (v as { option: string }).option : ''
    const name = pick(query?.name)
    const type = pick(query?.type)
    return (name && gameIcon(name, 'UNIQUE')) || (type && (gameIcon(type) ?? gameIcon(type, 'GEM'))) || null
  } catch {
    return null
  }
}

// The name up to a colon or dash, then shorter from the end (at most 4 words dropped).
function fromName (name: string): string | null {
  const head = name.split(/[:(\u2013\u2014]| - /)[0].replace(/,/g, '').trim()
  const words = head.split(/\s+/).filter(Boolean)
  for (let n = words.length; n >= 1 && n >= words.length - 4; n--) {
    const tryName = words.slice(0, n).join(' ')
    for (const ns of NS) {
      const art = gameIcon(tryName, ns)
      if (art) return art
    }
  }
  return null
}

// Only found art is kept: the item data may still be loading.
const found = new Map<string, string>()
export function searchArt (entry: { name: string, url: string }): string | null {
  const key = `${entry.url}\n${entry.name}`
  const had = found.get(key)
  if (had) return had
  const art = fromQuery(entry.url) ?? (entry.name ? fromName(entry.name) : null)
  if (art) found.set(key, art)
  return art
}

// The unique a saved search asks for by name, for the item tooltip on its row.
const named = new Map<string, { name: string } | null>()
export function searchItem (entry: { url: string }): { name: string } | null {
  let item = named.get(entry.url)
  if (item === undefined) {
    item = null
    try {
      const q = new URL(entry.url).searchParams.get('q')
      const name = q ? (JSON.parse(q) as { query?: { name?: unknown } }).query?.name : null
      if (typeof name === 'string' && name) item = { name }
    } catch {}
    named.set(entry.url, item)
  }
  return item
}
