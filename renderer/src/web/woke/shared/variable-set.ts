import { isPoe2Data } from '@/assets/data'
import { VARIABLE_UNIQUE_NAMES } from './variable-uniques'
import { VARIABLE_UNIQUE_NAMES_POE2 } from './variable-uniques-poe2'

// Every unique whose roll sets its price, for Boss runs, Search, the price
// check, the item tooltip and Net worth alike: Path of Building's list in PoE 1
// (variable-uniques.ts, generated), PoE 2's own (variable-uniques-poe2.ts).
// The game is read on each use: it is set after this module may have loaded.
const POE1_VARIABLE = new Set(VARIABLE_UNIQUE_NAMES)
const POE2_VARIABLE = new Set(VARIABLE_UNIQUE_NAMES_POE2)
const variableSet = () => isPoe2Data() ? POE2_VARIABLE : POE1_VARIABLE
export const VARIABLE_ITEMS: ReadonlySet<string> = {
  has: (name: string) => variableSet().has(name),
  get size () { return variableSet().size },
  forEach: (fn, self) => { variableSet().forEach((v, k) => fn.call(self, v, k, VARIABLE_ITEMS)) },
  entries: () => variableSet().entries(),
  keys: () => variableSet().keys(),
  values: () => variableSet().values(),
  [Symbol.iterator]: () => variableSet()[Symbol.iterator]()
} as ReadonlySet<string>
