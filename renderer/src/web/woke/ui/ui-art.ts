// The game look's art pick, per game. Kept apart from theme.ts (which styles the
// page as it loads) so tests and game.ts can use it without a document.
import { computed, shallowRef } from 'vue'
import { storedPref } from './stored-pref'

// The game look's art: Path of Exile 1's interface, Path of Exile 2's, or none
// (the original frames and controls). Only the game look uses it.
export type UiArt = 'poe1' | 'poe2' | 'simple'
export const UI_ARTS: Array<{ value: UiArt, label: string }> = [
  { value: 'poe1', label: 'PoE 1' },
  { value: 'poe2', label: 'PoE 2' },
  { value: 'simple', label: 'Simple' }
]

const isArt = (v: string | null): v is UiArt => !!v && UI_ARTS.some(a => a.value === v)

// Each game keeps its own art pick, and starts on its own game's art: PoE 2
// wears PoE 2's windows until the player picks another. PoE 2 takes over an
// earlier pick made before the split, unless that was PoE 1's art (the old
// default for both games, so most likely never picked).
const poe1Art = storedPref<UiArt>('woke.uiArt', v => isArt(v) ? v : 'poe1')
// Settled once and saved, so PoE 2's pick never follows PoE 1's key afterwards.
try {
  if (localStorage.getItem('woke.uiArt.poe2') == null) {
    const old = localStorage.getItem('woke.uiArt')
    localStorage.setItem('woke.uiArt.poe2', isArt(old) && old !== 'poe1' ? old : 'poe2')
  }
} catch {}
const poe2Art = storedPref<UiArt>('woke.uiArt.poe2', v => isArt(v) ? v : 'poe2')

/** The game this window's art pick belongs to; game.ts sets it at startup. */
export const artGame = shallowRef<'poe1' | 'poe2'>('poe1')

export const uiArt = computed<UiArt>({
  get: () => (artGame.value === 'poe2' ? poe2Art : poe1Art).value,
  set: (v) => { (artGame.value === 'poe2' ? poe2Art : poe1Art).value = v }
})

