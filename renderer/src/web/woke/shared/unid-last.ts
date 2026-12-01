// The last unidentified unique the price check worked out (UnidentifiedResolver),
// for Ctrl+Space: "unid" shows what it was, from the art or by elimination,
// and the other uniques it could have been. In memory only.
import { shallowRef } from 'vue'

export interface UnidLast {
  base: string
  // Every unique on the base it was told apart from, best match first when the art was read.
  candidates: string[]
  // Ruled out without the art (influence in PoE 1, gone from the game in PoE 2).
  ruledOut: string[]
  // What the price check settled on, and how.
  picked: string | null
  how: 'art' | 'only-one' | 'you' | 'unsure' | 'list'
  at: number
}

export const unidLast = shallowRef<UnidLast | null>(null)

export function noteUnid (u: Omit<UnidLast, 'at'>) {
  unidLast.value = { ...u, at: Date.now() }
}
