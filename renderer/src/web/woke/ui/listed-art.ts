// PoE 2 art the item data has none for yet ('%NOT_FOUND%': items a patch
// added, traps, many gems), learned from what the app loads anyway: poe.ninja's
// rows (background/poe2/ninja.ts) and trade listings (the price check). GGG's
// CDN urls hold a hash only GGG makes, so an item gets its picture once it's
// listed somewhere. Kept between starts; scripts/build-poe2-item-art.mjs puts
// the same pictures into the data for everyone.
import { ITEM_BY_REF, isPoe2Data, useArtFallback } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'

type Ns = BaseType['namespace']

const STORE_KEY = 'woke.poe2.listedArt'
// Far more than a patch adds: an old entry goes first past it.
const MAX = 2000
const URL_RE = /^https:\/\/web\.poecdn\.com\/gen\/image\/([\w-]+)\/[0-9a-f]+\/[\w.%-]+\.png$/

let art: Record<string, string> | null = null

/** A PoE 2 picture's url on GGG's CDN (a "/gen/image/..." path gets the host), or null. */
export function poe2IconUrl (src: unknown): string | null {
  if (typeof src !== 'string') return null
  const url = src.startsWith('/gen/image/') ? 'https://web.poecdn.com' + src : src
  const m = URL_RE.exec(url)
  if (!m) return null
  try {
    const b64 = m[1].replace(/-/g, '+').replace(/_/g, '/')
    const o = JSON.parse(atob(b64 + '='.repeat((4 - b64.length % 4) % 4)))?.[2]
    return o?.realm === 'poe2' && typeof o.f === 'string' ? url : null
  } catch {
    return null
  }
}

function store (): Record<string, string> {
  if (art) return art
  try { art = JSON.parse(localStorage.getItem(STORE_KEY) ?? '{}') ?? {} } catch { art = {} }
  return art!
}

/** The picture learned for an item with no art in the data, if any. */
export function listedArt (ns: Ns, name: string): string | undefined {
  return store()[`${ns}|${name}`]
}

/**
 * Remembers a listed picture for an item whose data has none. Anything
 * else (PoE 1, art the data has, a url that isn't a PoE 2 picture) is ignored.
 */
export function learnArt (ns: Ns, name: string | undefined, src: unknown): void {
  if (!name || !isPoe2Data()) return
  const url = poe2IconUrl(src)
  if (!url) return
  const key = `${ns}|${name}`
  const map = store()
  if (map[key] === url) return
  // Only where the data has no picture (a lookup already shows the one learned
  // before in its place): it never stands in for real art.
  const lines = ITEM_BY_REF(ns, name)
  if (!lines?.length || !lines.every(l => l.icon === '%NOT_FOUND%' || (map[key] != null && l.icon === map[key]))) return
  // Newest last, so the oldest go first past MAX.
  art = Object.fromEntries([...Object.entries(map).filter(([k]) => k !== key), [key, url]].slice(-MAX))
  try { localStorage.setItem(STORE_KEY, JSON.stringify(art)) } catch {}
}

/** A trade listing's item, as the fetch reply has it. */
export interface ListedItem { name?: string, baseType?: string, typeLine?: string, icon?: string, frameType?: number, identified?: boolean }

/**
 * A trade listing's picture: a unique's by its name, a gem's by its type, a
 * normal, magic or rare item's and currency's by its base (the same picture).
 */
export function learnListingArt (item: ListedItem | undefined): void {
  if (!item?.icon || !isPoe2Data()) return
  switch (item.frameType) {
    case 3: if (item.identified !== false) learnArt('UNIQUE', item.name, item.icon); break
    case 4: learnArt('GEM', item.baseType ?? item.typeLine, item.icon); break
    case 0: case 1: case 2: case 5: learnArt('ITEM', item.baseType, item.icon); break
  }
}

/** Every item lookup fills in a learned picture (PoE 2 only: the game check calls this). */
export function startListedArt (): void {
  useArtFallback((ns, name) => listedArt(ns, name))
}
