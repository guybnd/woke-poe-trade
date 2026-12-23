// Orders the Loot tab's own page steps against the editor's jumps, so the
// mouse's back button undoes whichever came last.
let stamp = 0
export function navStamp (): number {
  return ++stamp
}
