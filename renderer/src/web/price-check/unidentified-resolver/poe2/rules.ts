// PoE 2's stand-in for influence when listing what an unidentified unique can be
// (UnidentifiedResolver.vue). PoE 2 items carry no influence, but poe2wiki
// says which uniques can't drop at all: removed from the game, or never a drop
// (a recipe or quest reward comes identified). Those are ruled out, as PoE 1
// rules out a unique that never carries the item's influence: an unid Linen
// Wraps is Killjoy, since Blessed Bonds is gone. The item data also has
// "INCOMPLETE" placeholder rows (unreleased spears), which are no unique.
// PoE 2 only: loaded with import().
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { loadPoe2Uniques } from '@/assets/data/poe2/wiki'

export interface Poe2UnidRules {
  // Not a unique at all: left out of every list.
  hidden: (name: string) => boolean
  // Can't be this unidentified item: last in the Change list.
  ruledOut: (name: string) => string | null
}

export const PLACEHOLDER = /^INCOMPLETE$/i

export function rulesFrom (wiki: { get: (name: string) => { removed?: true, noDrop?: true } | undefined } | null): Poe2UnidRules {
  return {
    hidden: name => PLACEHOLDER.test(name),
    ruledOut: name => {
      const u = wiki?.get(name)
      if (u?.removed) return 'Not in the game any more'
      if (u?.noDrop) return 'Never drops'
      return null
    }
  }
}

let loading: Promise<Poe2UnidRules> | null = null
onSharedDataChange(() => { loading = null })

/** The rules. Rejects when the wiki pack does not load (offline): the next call tries again. */
export function loadPoe2UnidRules (): Promise<Poe2UnidRules> {
  loading ??= loadPoe2Uniques().then(w => rulesFrom(w), e => { loading = null; throw e })
  return loading
}
