// Base ranks: What's new's Show me asks the editor to open it. The drag and
// drop itself is BaseRanks.vue's.
import { ref } from 'vue'

// What's new's Show me: opens the editor on its Base ranks tab. The reader
// (the editor's tab) acts on an ask once, even when it's drawn again later.
// An ask nobody took within a few seconds (no filter loaded) is dropped, so
// opening the tab by hand later doesn't jump.
export const gearRanksAsk = ref(0)
let askedAt = 0
export function askGearRanks () {
  askedAt = Date.now()
  gearRanksAsk.value++
}
const seen = { tab: 0 }
export function takeRanksAsk (reader: keyof typeof seen): boolean {
  if (gearRanksAsk.value <= seen[reader]) return false
  if (Date.now() - askedAt > 15_000) { seen[reader] = gearRanksAsk.value; return false }
  seen[reader] = gearRanksAsk.value
  return true
}

// What's new's Show me for extra scores: Base ranks opens a class.
export const baseExtraAsk = ref(0)
export function askBaseExtra () { baseExtraAsk.value = Date.now(); askGearRanks() }

// What's new's Show me for the rare Legend: the Rare gear tab opens its fold
// when it's asked within a few seconds.
export const rareLegendAsk = ref(0)
export function askRareLegend () { rareLegendAsk.value = Date.now() }
// What's new › Identified mods: the Gear page shows its cards.
export const gearScoreAsk = ref(0)
export function askGearScore () { gearScoreAsk.value = Date.now() }
