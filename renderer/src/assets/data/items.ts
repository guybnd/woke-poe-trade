// The items of one game in one language: found by name, or by words in their line.
import type { BaseType } from './interfaces'
import { GameLines, lineOf } from './game-lines'
import { withArt } from './item-art'

type Namespace = BaseType['namespace']

export interface ItemLookups {
  ITEM_BY_TRANSLATED: (ns: Namespace, name: string) => BaseType[] | undefined
  ITEM_BY_REF: (ns: Namespace, name: string) => BaseType[] | undefined
  /** Items still in the game whose line has all these texts in it. */
  ITEMS_ITERATOR: (includes: string, andIncludes?: string[]) => Generator<BaseType>
  ALTQ_GEM_NAMES: () => Iterable<string>
  REPLICA_UNIQUE_NAMES: () => Iterable<string>
}

/**
 * @param repeatsBases PoE 2's data repeats some bases (two Ornate Bucklers with
 *   different Evasion); the item reader picks the one that fits the copy
 */
export function itemLookups (ndjson: string, names: Uint32Array, refNames: Uint32Array, repeatsBases: boolean): ItemLookups {
  const items = new GameLines(ndjson, line => JSON.parse(line) as BaseType)

  const finder = (table: Uint32Array, field: 'name' | 'refName') => (ns: Namespace, name: string) => {
    const start = lineOf(table, `${ns}::${name}`)
    if (start === undefined) return undefined
    // Items of one name follow each other, and only some kinds have several.
    const found: BaseType[] = []
    for (const item of items.from(start)) {
      if (item.namespace !== ns || item[field] !== name) break
      found.push(withArt(item, byRef))
      if (!item.disc && !item.unique && !repeatsBases) break
    }
    return found
  }
  const byRef = finder(refNames, 'refName')

  // A `gone` line (an item the game and the trade site dropped: a removed gem, a
  // pre-1.0 base or unique name, PoE 2's "INCOMPLETE" placeholders) is still
  // found by name, so an old copy reads, but lists and searches never offer it.
  function * listed (includes: string, andIncludes?: string[]) {
    for (const item of items.containing(includes, andIncludes)) {
      if (!item.gone) yield withArt(item, byRef)
    }
  }
  const namesOf = (includes: string) => {
    let known: string[] | undefined
    return () => (known ??= Array.from(listed(includes), item => item.name))
  }

  return {
    ITEM_BY_TRANSLATED: finder(names, 'name'),
    ITEM_BY_REF: byRef,
    ITEMS_ITERATOR: listed,
    ALTQ_GEM_NAMES: namesOf('altQuality":["Anomalous'),
    REPLICA_UNIQUE_NAMES: namesOf('refName":"Replica')
  }
}
