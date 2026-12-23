// How the Net worth window writes money, one copy for every screen: divines
// once poe.ninja's rate is in, before that the game's small unit (chaos, or
// exalts in PoE 2). The unit is the coin beside the number, or `unit` in text.
import { computed } from 'vue'
import { formatAmount, formatSigned } from '../ui/format'
import { exaltChaos, toSmall } from '../ui/small-unit'

// Divines keep two digits more than formatAmount from 0.01 up (a stash is
// mostly rows of 0.05 to 50 div); under that and over 100, formatAmount.
function divText (d: number): string {
  const size = Math.abs(d)
  return size >= 100 || size < 0.01 ? formatAmount(d) : d.toFixed(size >= 1 ? 1 : 2)
}

export function useMoney (divine: () => number | null | undefined) {
  const toDiv = (chaos: number) => { const d = divine(); return d ? chaos / d : toSmall(chaos) }
  return {
    /** Chaos in the unit shown: divines, or the small unit with no rate yet. */
    toDiv,
    /** That number as text. */
    div: (chaos: number) => divine() ? divText(toDiv(chaos)) : formatAmount(toDiv(chaos)),
    unit: computed(() => divine() ? 'd' : exaltChaos.value ? 'ex' : 'c'),
    /** A gain or loss already in the unit shown: "+1.2", "−16.0", "+312". */
    signed: (n: number) => formatSigned(n, x => x >= 100 ? formatAmount(x) : x.toFixed(1)),
    /** The chaos (PoE 2: exalts) behind a figure, for hover titles. */
    inChaos: (chaos: number) => exaltChaos.value
      ? `${formatAmount(Math.round(toSmall(chaos) * 10) / 10)} ex`
      : `${formatAmount(Math.round(chaos))} chaos`
  }
}

/** Green for a gain, red for a loss, `flat` for none or one under `least`. */
export function moneyTone (n: number | null | undefined, flat = '', least = 0): string {
  return n == null || n === 0 || Math.abs(n) < least ? flat : n > 0 ? 'w-up' : 'w-down'
}
