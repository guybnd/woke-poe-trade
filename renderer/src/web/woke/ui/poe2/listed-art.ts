// PoE 2 art the item data has none for yet ('%NOT_FOUND%': items a patch
// added, traps, many gems), learned from what the app loads anyway: poe.ninja's
// rows (background/poe2/ninja.ts) and trade listings (the price check, through
// the poe2ListingSeen hook). GGG's CDN urls hold a hash only GGG makes, so an
// item gets its picture once it's listed somewhere. Kept between starts;
// scripts/build-poe2-item-art.mjs puts the same pictures into the data for
// everyone. Loaded only in PoE 2 (web/woke/game.ts).
import { ITEM_BY_REF, isPoe2Data, useArtFallback } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { usePoe2ListingSeen, type SeenListing } from '@/web/price-check/filters/poe2-hooks'

type Ns = BaseType['namespace']

const STORE_KEY = 'woke.poe2.listedArt'
// Far more than a patch adds: an old entry goes first past it.
const MAX = 2000
const URL_RE = /^https:\/\/web\.poecdn\.com\/gen\/image\/([\w-]+)\/[0-9a-f]+\/[\w.%-]+\.png$/
// A name listed with two different pictures: neither is used (the data
// build's rule too), and none is learned for it again.
const CONFLICT = ''

let art: Record<string, string> | null = null
let pruned = false
// While stored names are checked against the data: lookups show the data's own art.
let checking = false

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

function save (map: Record<string, string>) {
  art = map
  try { localStorage.setItem(STORE_KEY, JSON.stringify(map)) } catch {}
}

// An item lookup as the data has it, without learned pictures.
function rawLookup (ns: Ns, name: string): BaseType[] | undefined {
  const was = checking
  checking = true
  try { return ITEM_BY_REF(ns, name) } finally { checking = was }
}

// The data has no art for this name.
function dataLacksArt (ns: Ns, name: string): boolean {
  const lines = rawLookup(ns, name)
  return !!lines?.length && lines.every(l => l.icon === '%NOT_FOUND%' || l.artFromBase)
}

function store (): Record<string, string> {
  if (!art) {
    try { art = JSON.parse(localStorage.getItem(STORE_KEY) ?? '{}') ?? {} } catch { art = {} }
  }
  // Once a start, at the first use (the data is loaded by then): names the
  // data now has art for (a newer data download) are dropped.
  if (!pruned && !checking && rawLookup('ITEM', 'Divine Orb')?.length) {
    pruned = true
    const map = art!
    const kept = Object.fromEntries(Object.entries(map).filter(([key]) => {
      const at = key.indexOf('|')
      return dataLacksArt(key.slice(0, at) as Ns, key.slice(at + 1))
    }))
    if (Object.keys(kept).length !== Object.keys(map).length) save(kept)
  }
  return art!
}

/** The picture learned for an item with no art in the data, if any. */
export function listedArt (ns: Ns, name: string): string | undefined {
  if (checking || !isPoe2Data()) return undefined
  return store()[`${ns}|${name}`] || undefined
}

/**
 * Remembers a listed picture for an item whose data has none. Anything
 * else (PoE 1, art the data has, a url that isn't a PoE 2 picture) is
 * ignored. A name keeps its first picture; a different one later marks it
 * as conflicting, and it gets none.
 */
export function learnArt (ns: Ns, name: string | undefined, src: unknown): void {
  if (!name || !isPoe2Data()) return
  const url = poe2IconUrl(src)
  if (!url) return
  const key = `${ns}|${name}`
  const map = store()
  const had = map[key]
  if (had === url || had === CONFLICT) return
  if (had === undefined && !dataLacksArt(ns, name)) return
  const value = had === undefined ? url : CONFLICT
  // Newest last, so the oldest go first past MAX.
  save(Object.fromEntries([...Object.entries(map).filter(([k]) => k !== key), [key, value]].slice(-MAX)))
}

/**
 * A trade listing's picture: a unique's by its name, a gem's by its type, a
 * normal, magic or rare item's and currency's by its base (the same picture).
 */
export function learnListingArt (item: SeenListing | undefined): void {
  if (!item?.icon || !isPoe2Data()) return
  switch (item.frameType) {
    case 3: if (item.identified !== false) learnArt('UNIQUE', item.name, item.icon); break
    case 4: learnArt('GEM', item.baseType ?? item.typeLine, item.icon); break
    case 0: case 1: case 2: case 5: learnArt('ITEM', item.baseType, item.icon); break
  }
}

/** Every item lookup fills in a learned picture, and listings teach them (PoE 2: game.ts calls this). */
export function startListedArt (): void {
  useArtFallback((ns, name) => listedArt(ns, name))
  usePoe2ListingSeen(learnListingArt)
}
