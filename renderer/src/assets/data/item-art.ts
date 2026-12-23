// Pictures for items whose data has none ('%NOT_FOUND%').
import type { BaseType } from './interfaces'

const NO_ART = '%NOT_FOUND%'
type FindByRef = (ns: BaseType['namespace'], refName: string) => BaseType[] | undefined

// Art learned while the app runs (PoE 2: web/woke/ui/poe2/listed-art.ts).
let learned: ((ns: BaseType['namespace'], refName: string) => string | undefined) | null = null
export function useArtFallback (fn: typeof learned) { learned = fn }

// PoE 2 pictures from the game's files that this app ships
// (public/images/poe2-art, listed in its files.json). Downloaded item data can
// be newer than the app and name pictures it lacks: those count as no art.
const SHIPPED_DIR = '/images/poe2-art/'
let shipped: Set<string> | undefined

export async function loadShippedArt (): Promise<void> {
  if (shipped) return
  const res = await fetch(`${import.meta.env.BASE_URL}images/poe2-art/files.json`).catch(() => null)
  const files = res?.ok ? await (res.json() as Promise<string[]>).catch(() => []) : []
  // A list that couldn't be read is asked for again with the next load.
  if (files.length) shipped = new Set(files.map(file => SHIPPED_DIR + file))
}

export function withArt (item: BaseType, findByRef: FindByRef): BaseType {
  if (item.icon !== NO_ART) return item

  const own = item.localArt && shipped?.has(item.localArt) ? item.localArt : learned?.(item.namespace, item.refName)
  if (own) {
    item.icon = own
    return item
  }
  // A unique with no art of its own yet (PoE 2 1.0's Agnar) looks like its
  // base until a listing teaches its own; artFromBase keeps it marked as artless.
  if (item.namespace === 'UNIQUE' && item.unique?.base) {
    const base = findByRef('ITEM', item.unique.base)?.find(base => base.icon !== NO_ART)
    if (base) {
      item.icon = base.icon
      item.artFromBase = true
    }
  }
  return item
}
